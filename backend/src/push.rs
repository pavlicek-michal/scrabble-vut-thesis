//! Notifications on phones and computers, also when the app is closed (Web Push). The message is
//! encrypted for the browser (RFC 8291) and goes through the service of its maker, to which the
//! server proves its identity by a signature (VAPID, RFC 8292).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use anyhow::{Context, anyhow};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as BASE64;
use hkdf::Hkdf;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{PublicKey, SecretKey};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Sha256;

use crate::AppState;
use crate::db::User;
use crate::error::ApiError;

/// Services of the browsers. The address comes from the visitor, so the server mustn't send
/// requests anywhere else.
const SERVICES: &[&str] = &[
    "fcm.googleapis.com",
    ".push.apple.com",
    ".push.services.mozilla.com",
    ".notify.windows.com",
];
/// An undelivered message is thrown away after this time. Games of friends take weeks.
const KEEP_SECONDS: u32 = 28 * 24 * 60 * 60;
const TIMEOUT: Duration = Duration::from_secs(15);

/// A browser that wants notifications, as its `PushSubscription` describes it.
#[derive(Clone, Debug, Deserialize)]
pub struct Subscription {
    pub endpoint: String,
    pub keys: Keys,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Keys {
    pub p256dh: String,
    pub auth: String,
}

#[derive(Clone, Serialize)]
pub struct Notification {
    pub title: String,
    pub body: String,
    /// Path opened by a tap.
    pub url: String,
    /// A newer notification replaces the older one with the same tag.
    pub tag: String,
    /// The number on the icon of the app: games where others wait for this player.
    pub waiting: usize,
}

/// The identity of this server.
pub struct Vapid {
    key: SecretKey,
    /// The address of the app, a contact for the services.
    subject: String,
}

/// `Gone` means that the browser doesn't want notifications anymore.
#[derive(Debug)]
pub enum PushError {
    Gone,
    Failed(anyhow::Error),
}

impl Vapid {
    pub fn new(key: &str, subject: String) -> anyhow::Result<Self> {
        let key = SecretKey::from_slice(&BASE64.decode(key)?).map_err(|e| anyhow!("{e}"))?;
        Ok(Vapid { key, subject })
    }

    pub fn random_key() -> String {
        BASE64.encode(random_secret().to_bytes())
    }

    pub fn public_key(&self) -> String {
        BASE64.encode(public_bytes(&self.key.public_key()))
    }

    fn authorization(&self, endpoint: &str, now: u64) -> anyhow::Result<String> {
        let host = host(endpoint).context("bad endpoint")?;
        let claims = json!({
            "aud": format!("https://{host}"),
            "exp": now + 12 * 60 * 60,
            "sub": self.subject,
        });
        let header = BASE64.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let token = format!("{header}.{}", BASE64.encode(claims.to_string()));
        let signature: Signature = SigningKey::from(&self.key).sign(token.as_bytes());
        let signature = BASE64.encode(signature.to_bytes());
        Ok(format!(
            "vapid t={token}.{signature}, k={}",
            self.public_key()
        ))
    }

    /// Blocks until the service answers.
    pub fn send(&self, to: &Subscription, message: &Notification) -> Result<(), PushError> {
        self.try_send(to, message).map_err(PushError::Failed)?
    }

    fn try_send(
        &self,
        to: &Subscription,
        message: &Notification,
    ) -> anyhow::Result<Result<(), PushError>> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let body = encrypt(
            &serde_json::to_vec(message)?,
            &to.keys,
            &random_secret(),
            rand::random(),
        )?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .max_redirects(0)
            .build()
            .into();
        let response = agent
            .post(&to.endpoint)
            .header("Authorization", self.authorization(&to.endpoint, now)?)
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .header("TTL", KEEP_SECONDS.to_string())
            .header("Urgency", "high")
            .send(&body[..])?;
        Ok(match response.status().as_u16() {
            200..300 => Ok(()),
            404 | 410 => Err(PushError::Gone),
            status => {
                let reason = response.into_body().read_to_string().unwrap_or_default();
                Err(PushError::Failed(anyhow!("{status} {reason}")))
            }
        })
    }
}

fn random_secret() -> SecretKey {
    loop {
        // nearly every number is a valid key
        if let Ok(key) = SecretKey::from_slice(&rand::random::<[u8; 32]>()) {
            return key;
        }
    }
}

fn public_bytes(key: &PublicKey) -> Vec<u8> {
    key.to_sec1_point(false).as_bytes().to_vec()
}

fn encrypt(
    message: &[u8],
    keys: &Keys,
    sender: &SecretKey,
    salt: [u8; 16],
) -> anyhow::Result<Vec<u8>> {
    let error = |e: &dyn std::fmt::Display| anyhow!("encrypting a notification: {e}");
    let receiver =
        PublicKey::from_sec1_bytes(&BASE64.decode(&keys.p256dh)?).map_err(|e| error(&e))?;
    let auth = BASE64.decode(&keys.auth)?;
    let sender_public = public_bytes(&sender.public_key());
    let shared = p256::ecdh::diffie_hellman(sender.to_nonzero_scalar(), receiver.as_affine());

    let expand = |salt: &[u8], secret: &[u8], info: &[u8], output: &mut [u8]| {
        Hkdf::<Sha256>::new(Some(salt), secret)
            .expand(info, output)
            .map_err(|e| error(&e))
    };
    let info = [
        b"WebPush: info\0",
        &public_bytes(&receiver)[..],
        &sender_public,
    ]
    .concat();
    let (mut secret, mut key, mut nonce) = ([0; 32], [0; 16], [0; 12]);
    expand(&auth, shared.raw_secret_bytes(), &info, &mut secret)?;
    expand(&salt, &secret, b"Content-Encoding: aes128gcm\0", &mut key)?;
    expand(&salt, &secret, b"Content-Encoding: nonce\0", &mut nonce)?;

    // 2 marks the last record, there is only one
    let padded = [message, &[2]].concat();
    let encrypted = Aes128Gcm::new(&key.into())
        .encrypt(&Nonce::from(nonce), &padded[..])
        .map_err(|e| error(&e))?;
    let size = 4096_u32.to_be_bytes();
    let length = [u8::try_from(sender_public.len())?];
    Ok([&salt[..], &size, &length, &sender_public, &encrypted].concat())
}

/// The host of an address without a port and a name, which services don't use.
fn host(endpoint: &str) -> Option<&str> {
    let host = endpoint.strip_prefix("https://")?.split('/').next()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
    (!host.is_empty() && host.chars().all(plain)).then_some(host)
}

fn is_service(endpoint: &str) -> bool {
    host(endpoint).is_some_and(|host| {
        SERVICES
            .iter()
            .any(|service| host == *service || service.starts_with('.') && host.ends_with(service))
    })
}

#[derive(Serialize)]
pub struct Key {
    key: String,
}

pub async fn key(State(app): State<AppState>) -> Json<Key> {
    Json(Key {
        key: app.vapid.public_key(),
    })
}

pub async fn subscribe(
    State(app): State<AppState>,
    user: User,
    Json(subscription): Json<Subscription>,
) -> Result<StatusCode, ApiError> {
    let Subscription { endpoint, keys } = &subscription;
    let valid = is_service(endpoint)
        && endpoint.len() < 2000
        && encrypt(b"", keys, &random_secret(), [0; 16]).is_ok();
    if !valid {
        return Err(ApiError::BadRequest("bad_subscription"));
    }
    app.db.subscribe(&user.id, &subscription)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Endpoint {
    endpoint: String,
}

/// Whoever knows the secret address can end it, also after signing out.
pub async fn unsubscribe(
    State(app): State<AppState>,
    Json(Endpoint { endpoint }): Json<Endpoint>,
) -> Result<StatusCode, ApiError> {
    app.db.unsubscribe(&endpoint)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;

    #[test]
    fn encrypts_like_the_example_in_the_standard() {
        // RFC 8291, appendix A
        let keys = Keys {
            p256dh: "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4".into(),
            auth: "BTBZMqHH6r4Tts7J_aSIgg".into(),
        };
        let sender = BASE64.decode("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw");
        let sender = SecretKey::from_slice(&sender.unwrap()).unwrap();
        let salt = BASE64.decode("DGv6ra1nlYgDCS1FRnbzlw").unwrap();
        let message = b"When I grow up, I want to be a watermelon";
        let encrypted = encrypt(message, &keys, &sender, salt.try_into().unwrap()).unwrap();
        assert_eq!(
            BASE64.encode(encrypted),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocIn\
             mYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQ\
             exSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn signs_for_the_service_that_gets_the_message() {
        let vapid = Vapid::new(&Vapid::random_key(), "https://example.com".into()).unwrap();
        let header = vapid.authorization("https://web.push.apple.com/abc", 1000);
        let header = header.unwrap();
        let token = header.strip_prefix("vapid t=").unwrap();
        let (token, key) = token.split_once(", k=").unwrap();
        assert_eq!(key, vapid.public_key());
        let (signed, signature) = token.rsplit_once('.').unwrap();
        let signature = Signature::from_slice(&BASE64.decode(signature).unwrap()).unwrap();
        let verifier = *SigningKey::from(&vapid.key).verifying_key();
        verifier.verify(signed.as_bytes(), &signature).unwrap();
        let claims = BASE64.decode(signed.split_once('.').unwrap().1).unwrap();
        let claims: serde_json::Value = serde_json::from_slice(&claims).unwrap();
        assert_eq!(claims["aud"], "https://web.push.apple.com");
        assert_eq!(claims["exp"], 1000 + 12 * 60 * 60);
    }

    #[test]
    fn only_known_services_get_requests() {
        assert!(is_service("https://fcm.googleapis.com/fcm/send/abc"));
        assert!(is_service("https://web.push.apple.com/abc"));
        assert!(is_service("https://db5p.notify.windows.com/w/?token=a"));
        for bad in [
            "http://fcm.googleapis.com/a",
            "https://127.0.0.1/a",
            "https://evilfcm.googleapis.com/a",
            "https://fcm.googleapis.com.evil.com/a",
            "https://fcm.googleapis.com@evil.com/a",
            "https://fcm.googleapis.com:22/a",
            "https://evil.com#.push.apple.com/",
        ] {
            assert!(!is_service(bad), "{bad}");
        }
    }
}
