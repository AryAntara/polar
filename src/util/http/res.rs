use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip)]
    pub status: StatusCode,
}

impl<T: Serialize> ApiResponse<T> {
    /// Send message with given serialized data
    pub fn success(data: T, message: impl Into<String>) -> (StatusCode, Json<Self>) {
        (
            StatusCode::OK,
            Json(Self {
                success: true,
                message: message.into(),
                data: Some(data),
                status: StatusCode::OK,
            }),
        )
    }

    /// Send message with given serialized data
    pub fn success_with_cookie(
        jar: CookieJar,
        data: T,
        message: impl Into<String>,
    ) -> (StatusCode, CookieJar, Json<Self>) {
        (
            StatusCode::OK,
            jar,
            Json(Self {
                success: true,
                message: message.into(),
                data: Some(data),
                status: StatusCode::OK,
            }),
        )
    }

    /// Created entry response
    pub fn created(data: T, message: impl Into<String>) -> (StatusCode, Json<Self>) {
        (
            StatusCode::CREATED,
            Json(Self {
                success: true,
                message: message.into(),
                data: Some(data),
                status: StatusCode::CREATED,
            }),
        )
    }

    /// Only message response
    pub fn message(status: StatusCode, message: impl Into<String>) -> (StatusCode, Json<Self>) {
        (
            status,
            Json(Self {
                success: true,
                message: message.into(),
                data: None,
                status,
            }),
        )
    }
}

//
impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        let status = self.status;
        (status, Json(self)).into_response()
    }
}
