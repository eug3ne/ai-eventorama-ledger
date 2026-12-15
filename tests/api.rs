use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_its_version(app: Application) {
    app.get("/api/version").await.assert_ok().assert_json(json!({
        "data": {
            "api": "v1",
            "framework": laravel::VERSION,
        }
    }));
}

#[laravel::test]
async fn api_errors_use_the_shared_contract(app: Application) {
    app.get("/api/missing")
        .await
        .assert_not_found()
        .assert_json_path("error.code", "not_found")
        .assert_json_path("error.message", "Not Found")
        .assert_json_structure(json!({
            "error": ["code", "message", "request_id"]
        }));
}

#[laravel::test]
async fn liveness_and_readiness_are_available(app: Application) {
    app.get("/up").await.assert_ok();

    app.get("/ready")
        .await
        .assert_ok()
        .assert_json_path("status", "ready")
        .assert_json_path("checks.database", true)
        .assert_json_path("checks.cache", true)
        .assert_json_path("checks.storage", true);
}
