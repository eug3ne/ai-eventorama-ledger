use std::time::Duration;

use laravel::{cache, db, storage};

pub struct DependencyChecks {
    pub database: bool,
    pub cache: bool,
    pub storage: bool,
}

impl DependencyChecks {
    pub fn ready(&self) -> bool {
        self.database && self.cache && self.storage
    }
}

pub async fn checks() -> DependencyChecks {
    DependencyChecks {
        database: check_database().await,
        cache: check_cache().await,
        storage: check_storage().await,
    }
}

pub async fn verify_storage_write() -> laravel::Result<()> {
    const PATH: &str = "foundation/verification.txt";

    storage::put(PATH, "verified").await?;
    let contents = storage::get(PATH).await?;
    storage::delete(PATH).await?;

    if contents.as_ref() != b"verified" {
        return Err(laravel::Error::msg("the storage verification contents did not match"));
    }

    Ok(())
}

async fn check_database() -> bool {
    tokio::time::timeout(Duration::from_secs(2), db::query!("SELECT 1").statement())
        .await
        .is_ok_and(|result| result.is_ok())
}

async fn check_cache() -> bool {
    tokio::time::timeout(Duration::from_secs(2), cache::has("foundation:readiness"))
        .await
        .is_ok_and(|result| result.is_ok())
}

async fn check_storage() -> bool {
    tokio::time::timeout(Duration::from_secs(2), storage::exists(".readiness"))
        .await
        .is_ok_and(|result| result.is_ok())
}
