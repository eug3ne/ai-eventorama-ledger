use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

pub trait EventContract {
    const NAME: &'static str;
    const VERSION: u16;
}

#[derive(Debug, Serialize)]
pub struct EventMetadata {
    pub id: Uuid,
    pub occurred_at: Timestamp,
    pub schema_version: u16,
}

impl EventMetadata {
    pub fn new(schema_version: u16) -> Self {
        Self {
            id: laravel::str::uuid(),
            occurred_at: laravel::now().timestamp(),
            schema_version,
        }
    }
}
