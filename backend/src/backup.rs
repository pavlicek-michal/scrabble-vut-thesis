//! Copies of the database, one for each day of the last week.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::Context;
use tokio::task::spawn_blocking;

use crate::db::Db;

const HOUR: u64 = 60 * 60;
const COPIES: u64 = 7;

/// Copies the database every day for as long as the server runs.
pub async fn keep(db: Arc<Db>, folder: PathBuf) {
    loop {
        let (db, folder) = (db.clone(), folder.clone());
        match spawn_blocking(move || copy(&db, &folder, SystemTime::now())).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::error!("backup: {error:?}"),
            Err(error) => tracing::error!("backup: {error}"),
        }
        // more often than needed, because the computer may sleep
        tokio::time::sleep(Duration::from_secs(HOUR)).await;
    }
}

/// Replaces the copy from the same day of the last week, unless today's is there.
fn copy(db: &Db, folder: &Path, now: SystemTime) -> anyhow::Result<()> {
    let day = now.duration_since(SystemTime::UNIX_EPOCH)?.as_secs() / (24 * HOUR);
    let file = folder.join(format!("daily-{}.db", day % COPIES));
    let written = file.metadata().and_then(|data| data.modified());
    let age = written.map(|written| now.duration_since(written).unwrap_or_default());
    if age.is_ok_and(|age| age < Duration::from_secs(24 * HOUR)) {
        return Ok(());
    }
    std::fs::create_dir_all(folder)?;
    // the old copy stays until the new one is whole
    let unfinished = folder.join("unfinished.db");
    if unfinished.exists() {
        std::fs::remove_file(&unfinished)?;
    }
    db.copy_to(&unfinished).context("copying the database")?;
    std::fs::rename(&unfinished, &file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_of_copies_is_kept() {
        let folder = std::env::temp_dir().join(format!("slovosled-{}", crate::db::new_id()));
        let db = Db::in_memory();
        let user = db
            .register(None, "Petr", "petr@example.com", "hash")
            .unwrap()
            .unwrap();
        let now = SystemTime::now();
        copy(&db, &folder, now).unwrap();
        copy(&db, &folder, now).unwrap();
        let files = || std::fs::read_dir(&folder).unwrap().count();
        assert_eq!(files(), 1);
        for day in 1..20 {
            copy(&db, &folder, now + Duration::from_secs(day * 24 * HOUR)).unwrap();
        }
        assert_eq!(files(), 7);
        let any = std::fs::read_dir(&folder).unwrap().next().unwrap().unwrap();
        let restored = Db::open(&any.path()).unwrap();
        let found = restored.user_by_email("petr@example.com").unwrap().unwrap();
        assert_eq!(found.0.id, user.id);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
