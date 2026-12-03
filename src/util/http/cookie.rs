use axum_extra::extract::cookie::{Cookie, SameSite};
use time::Duration;

pub fn set_cookie(
    key: String,
    value: String,
    max_age_secs: u64,
    secure: bool,
    path: &'static str,
) -> Cookie<'static> {
    Cookie::build((key, value))
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .path(path)
        .max_age(Duration::seconds(max_age_secs as i64))
        .build()
}

pub fn clear_cookie(key: String, path: &'static str) -> Cookie<'static> {
    Cookie::build((key, ""))
        .http_only(true)
        .path(path)
        .max_age(Duration::ZERO)
        .build()
}
