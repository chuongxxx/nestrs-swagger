//! Port map for upstream `lib/explorers/api-consumes.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_CONSUMES;
use serde_json::{Map, Value, json};

pub fn exploreApiConsumesMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_CONSUMES).cloned()
}

pub fn exploreGlobalApiConsumesMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_CONSUMES)
        .map(|consumes| json!({ "consumes": consumes }))
}
