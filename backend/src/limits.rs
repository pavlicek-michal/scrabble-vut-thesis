//! Limits on how often one visitor may do something. They are kept in memory only.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;

use crate::error::ApiError;

#[derive(Clone, Copy)]
pub struct Limit {
    name: &'static str,
    count: u32,
    period: Duration,
}

/// Attempts to guess a password, by address and by account.
pub const PASSWORDS: Limit = Limit::new("password", 30, 15);
pub const ACCOUNT_PASSWORDS: Limit = Limit::new("account", 60, 15);
/// E-mails to one address. Anybody can write a foreign one in the registration.
pub const MAILS: Limit = Limit::new("mail", 30, 24 * 60);
/// Links for a new password to one address.
pub const RESETS: Limit = Limit::new("reset", 3, 60);
/// New accounts. A whole school can share one address.
pub const NEW_ACCOUNTS: Limit = Limit::new("new", 100, 60);

impl Limit {
    const fn new(name: &'static str, count: u32, minutes: u64) -> Self {
        Limit {
            name,
            count,
            period: Duration::from_secs(minutes * 60),
        }
    }
}

/// Uses of each limit by each visitor: how many and when the period ends.
#[derive(Default)]
pub struct Limits(Mutex<HashMap<(&'static str, String), (u32, Instant)>>);

impl Limits {
    /// Counts one use of the limit, fails if there were too many.
    pub fn check(&self, limit: Limit, who: &str) -> Result<(), ApiError> {
        self.check_at(limit, who, Instant::now())
    }

    fn check_at(&self, limit: Limit, who: &str, now: Instant) -> Result<(), ApiError> {
        let mut uses = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if uses.len() > 10_000 {
            uses.retain(|_, (_, end)| *end > now);
        }
        let entry = uses
            .entry((limit.name, who.to_lowercase()))
            .or_insert((0, now + limit.period));
        if entry.1 <= now {
            *entry = (0, now + limit.period);
        }
        if entry.0 >= limit.count {
            return Err(ApiError::TooManyRequests);
        }
        entry.0 += 1;
        Ok(())
    }
}

/// Address of the visitor.
pub struct Client(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Client {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        let ConnectInfo(peer) = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .ok_or_else(|| ApiError::Internal(anyhow::anyhow!("the server hides addresses")))?;
        Ok(Client(client(peer.ip(), &parts.headers)))
    }
}

fn client(peer: IpAddr, headers: &HeaderMap) -> String {
    let peer = peer.to_canonical();
    let local = match peer {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
    };
    // Only the reverse proxy on our side is trusted. It adds the address to the end, anything
    // before could have been made up by the visitor.
    let forwarded = headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()
        .and_then(|value| value.to_str().ok()?.rsplit(',').next()?.trim().parse().ok());
    match if local {
        forwarded.unwrap_or(peer)
    } else {
        peer
    } {
        IpAddr::V4(ip) => ip.to_string(),
        // one household gets the whole /64 network
        IpAddr::V6(ip) => format!("{:x?}", &ip.segments()[..4]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_per_visitor_and_period() {
        let limits = Limits::default();
        let limit = Limit::new("test", 2, 1);
        let start = Instant::now();
        let check = |who, seconds| {
            limits
                .check_at(limit, who, start + Duration::from_secs(seconds))
                .is_ok()
        };
        assert!(check("a", 0) && check("A", 1));
        assert!(!check("a", 59));
        assert!(check("b", 59));
        assert!(check("a", 61));
    }

    #[test]
    fn only_a_local_proxy_can_forward_an_address() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "1.1.1.1, 2.2.2.2".parse().unwrap());
        let client = |peer: &str| client(peer.parse().unwrap(), &headers);
        assert_eq!(client("127.0.0.1"), "2.2.2.2");
        assert_eq!(client("::ffff:10.0.0.1"), "2.2.2.2");
        assert_eq!(client("3.3.3.3"), "3.3.3.3");
    }
}
