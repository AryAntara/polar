use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use validator::Validate;

use crate::util::http::error::AppError;

pub struct ValidJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|err| AppError::BadRequest(err.to_string(), None))?;

        if let Err(errors) = value.validate() {
            let mut error_bags = HashMap::new();

            for (field, field_errors) in errors.field_errors() {
                let Some(first_err) = field_errors.first() else {
                    continue;
                };

                let msg = first_err
                    .message
                    .as_ref()
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| format!("Validation error on {}", field));

                // Schema-level error, convert format
                let key = if field == "__all__" {
                    first_err
                        .params
                        .get("field")
                        .and_then(|v| v.as_str())
                        .unwrap_or("_schema")
                        .to_string()
                } else {
                    field.to_string()
                };

                error_bags.insert(key, msg);
            }

            return Err(AppError::BadRequest(
                "Validation failed".to_string(),
                Some(error_bags),
            ));
        }

        Ok(ValidJson(value))
    }
}
