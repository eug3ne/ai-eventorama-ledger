use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
}

impl<T> ApiResponse<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: ApiErrorBody,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, request_id: impl Into<String>) -> Self {
        Self {
            error: ApiErrorBody {
                code: code.into(),
                message: message.into(),
                details: None,
                request_id: request_id.into(),
            },
        }
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.error.details = Some(details);
        self
    }
}

#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
    pub request_id: String,
}

pub fn error_response(response: Response, error: &laravel::Error, request: &Request, debug: bool) -> Response {
    let status = response.status();
    let code = match status.as_u16() {
        400 => "bad_request",
        401 => "unauthenticated",
        403 => "forbidden",
        404 => "not_found",
        409 => "conflict",
        422 => "validation_failed",
        429 => "too_many_requests",
        503 => "service_unavailable",
        _ => "server_error",
    };
    let message = if status.is_server_error() && !debug {
        "Server Error".to_owned()
    } else {
        error.to_string()
    };
    let mut body = ApiError::new(code, message, request.id().unwrap_or_default());

    if let Some(invalid) = error.downcast_ref::<laravel::validation::InvalidInput>() {
        body = body.with_details(serde_json::json!({ "fields": invalid.errors() }));
    }

    let mut rendered = (status, Json(body)).into_response();
    *rendered.headers_mut() = response.headers().clone();
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_responses_have_a_stable_shape() {
        let error = ApiError::new("not_found", "Not Found", "request-123")
            .with_details(serde_json::json!({ "resource": "user" }));
        let json = serde_json::to_value(error).expect("error should serialize");

        assert_eq!(json["error"]["code"], "not_found");
        assert_eq!(json["error"]["request_id"], "request-123");
        assert_eq!(json["error"]["details"]["resource"], "user");
    }
}
