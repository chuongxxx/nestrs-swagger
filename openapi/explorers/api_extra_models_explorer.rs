//! Port map for upstream `lib/explorers/api-extra-models.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_EXTRA_MODELS;
use serde_json::{Value, json};

pub fn exploreApiExtraModelsMetadata(metadata: &Value) -> Value {
    metadata
        .get(API_EXTRA_MODELS)
        .cloned()
        .unwrap_or_else(|| json!([]))
}

pub fn exploreGlobalApiExtraModelsMetadata(metadata: &Value) -> Value {
    metadata
        .get(API_EXTRA_MODELS)
        .cloned()
        .unwrap_or_else(|| json!([]))
}
