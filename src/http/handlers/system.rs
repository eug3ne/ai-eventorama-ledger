use laravel::config::Section;
use laravel::http::RequestId;
use laravel::prelude::*;
use serde_json::json;

use crate::foundation::{api::ApiResponse, config::ApiConfig, health};

pub async fn version(config: Section<ApiConfig>) -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::new(json!({
        "api": config.version,
        "framework": laravel::VERSION,
    })))
}

pub async fn readiness(request_id: RequestId) -> Response {
    let checks = health::checks().await;
    let ready = checks.ready();
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    Json(json!({
        "status": if ready { "ready" } else { "not_ready" },
        "checks": {
            "database": checks.database,
            "cache": checks.cache,
            "storage": checks.storage,
        },
        "request_id": request_id.to_string(),
    }))
    .with_status(status)
}
