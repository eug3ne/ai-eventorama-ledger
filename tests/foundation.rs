use app::{events::FoundationVerified, jobs::VerifyFoundation, workflows::FoundationVerification};
use laravel::testing::prelude::*;
use laravel::{broadcast, storage};

#[laravel::test]
async fn the_foundation_job_verifies_storage_and_broadcasts(app: Application) {
    let _disk = storage::fake("local").expect("local disk fake");
    let broadcasts = broadcast::fake();

    app.job(VerifyFoundation { user_id: 42 }).await.assert_succeeded();

    broadcasts.assert_broadcasted_where::<FoundationVerified>(|event| {
        event.payload["user_id"] == 42 && event.channels == ["private-users.42"]
    });
}

#[laravel::test]
async fn the_foundation_workflow_runs_each_step(app: Application) {
    let _disk = storage::fake("local").expect("local disk fake");
    let broadcasts = broadcast::fake();

    let run = app.workflow(FoundationVerification { user_id: 42 }).await;

    run.assert_step_ran("verify storage")
        .assert_step_ran("broadcast verification")
        .assert_completed();
    broadcasts.assert_broadcasted::<FoundationVerified>();
}
