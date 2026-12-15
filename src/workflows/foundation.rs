use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

use crate::{events::FoundationVerified, foundation::health};

#[derive(Queueable)]
pub struct FoundationVerification {
    pub user_id: u64,
}

#[workflow(name = "foundation.verify")]
impl FoundationVerification {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("verify storage", health::verify_storage_write()).await?;

        run.step("broadcast verification", async move {
            FoundationVerified {
                user_id: self.user_id,
                checked_at: laravel::now().timestamp(),
            }
            .dispatch()
            .await
        })
        .await
    }
}
