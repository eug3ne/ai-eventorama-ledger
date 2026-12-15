use laravel::console::{Console, command};

use crate::{foundation::health, jobs::VerifyFoundation, models::User, workflows::FoundationVerification};

/// Verify configured dependencies and optionally exercise queues, workflows, and broadcasting.
#[command("foundation:verify")]
pub async fn verify(
    /// Verify asynchronous capabilities for this user ID.
    user_id: Option<u64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let checks = health::checks().await;

    if !checks.ready() {
        return Err(laravel::Error::msg(
            "one or more foundation dependencies are unavailable",
        ));
    }

    health::verify_storage_write().await?;
    console.success("Database, cache, and storage checks passed.");

    if let Some(user_id) = user_id {
        User::find_or_fail(user_id).await?;

        let job_id = VerifyFoundation { user_id }.dispatch().await?;
        let run_id = FoundationVerification { user_id }.start().await?;
        console.line(format!("Verification job queued: {job_id}"));
        console.line(format!("Verification workflow started: {run_id}"));
    }

    Ok(())
}
