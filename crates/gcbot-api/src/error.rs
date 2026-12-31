use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::error::AppError as CoreError;
use serde_json::json;

#[derive(Debug)]
pub struct ApiError(pub CoreError);

impl From<CoreError> for ApiError {
    fn from(e: CoreError) -> Self {
        ApiError(e)
    }
}

#[allow(non_snake_case)]
impl ApiError {
    pub fn BadRequest(msg: String) -> Self {
        ApiError(CoreError::BadRequest(msg))
    }
    pub fn Unauthorized(msg: String) -> Self {
        ApiError(CoreError::Unauthorized(msg))
    }
    pub fn Forbidden(msg: String) -> Self {
        ApiError(CoreError::Forbidden(msg))
    }
    pub fn NotFound(msg: String) -> Self {
        ApiError(CoreError::NotFound(msg))
    }
    pub fn Conflict(msg: String) -> Self {
        ApiError(CoreError::Conflict(msg))
    }
    pub fn Internal(msg: String) -> Self {
        ApiError(CoreError::Internal(msg))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let err = self.0;
        let status = match &err {
            CoreError::BadRequest(_) => StatusCode::BAD_REQUEST,
            CoreError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            CoreError::Forbidden(_) => StatusCode::FORBIDDEN,
            CoreError::NotFound(_) => StatusCode::NOT_FOUND,
            CoreError::Conflict(_) => StatusCode::CONFLICT,
            CoreError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let public_message = match &err {
            CoreError::Internal(detail) => {
                tracing::error!("internal api error: {detail}");
                "服务器内部错误，请查看服务端日志".to_string()
            }
            other => other.to_string(),
        };
        (
            status,
            Json(json!({
                "error": { "code": err.code(), "message": public_message }
            })),
        )
            .into_response()
    }
}
