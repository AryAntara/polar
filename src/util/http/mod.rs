use axum::{Json, http::StatusCode};
use axum_extra::extract::CookieJar;

use crate::util::http::{error::AppError, res::ApiResponse};

pub mod cookie;
pub mod error;
pub mod extractor;
pub mod middleware;
pub mod res;

pub type HttpResult<T> = Result<(StatusCode, Json<ApiResponse<T>>), AppError>;
pub type WithCookieResult<T> = Result<(StatusCode, CookieJar, Json<ApiResponse<T>>), AppError>;
