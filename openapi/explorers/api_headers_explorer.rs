//! Port map for upstream `lib/explorers/api-headers.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_HEADERS;
use serde_json::{Value, json};

pub fn exploreGlobalApiHeaderMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_HEADERS)
        .map(|headers| json!({ "root": { "parameters": headers }, "depth": 1 }))
}
