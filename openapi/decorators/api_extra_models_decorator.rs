//! Port map for upstream `lib/decorators/api-extra-models.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

use super::helpers::record;
use crate::openapi::constants::decorator_keys::API_EXTRA_MODELS;

pub fn ApiExtraModels(models: impl IntoIterator<Item = impl Into<String>>) -> Value {
    record(
        API_EXTRA_MODELS,
        Value::Array(
            models
                .into_iter()
                .map(|model| json!(model.into()))
                .collect(),
        ),
    )
}
