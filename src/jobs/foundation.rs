use laravel::queue::{Queueable, job};

use crate::{events::FoundationVerified, foundation::health};

#[derive(Queueable)]
pub struct VerifyFoundation {
    pub user_id: u64,
}

#[job(name = "foundation.verify")]
impl VerifyFoundation {
    async fn handle(self) -> laravel::Result<()> {
        health::verify_storage_write().await?;

        FoundationVerified {
            user_id: self.user_id,
            checked_at: laravel::now().timestamp(),
        }
        .dispatch()
        .await
    }
}
