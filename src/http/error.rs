use laravel::http::{IntoResponse, Json, Response, StatusCode};
use serde_json::json;

pub fn json_error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({
            "code": code,
            "message": message,
        })),
    )
        .into_response()
}
