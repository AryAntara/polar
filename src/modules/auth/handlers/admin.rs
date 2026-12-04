use serde::Serialize;

use crate::{
    modules::auth::extractor::AdminUser,
    util::http::{HttpResult, res::ApiResponse},
};

#[derive(Serialize)]
pub struct AdminPing {
    message: &'static str,
}

pub async fn ping(_admin: AdminUser) -> HttpResult<AdminPing> {
    Ok(ApiResponse::success(
        AdminPing { message: "pong" },
        "Admin access granted",
    ))
}
