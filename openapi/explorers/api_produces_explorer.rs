//! Port map for upstream `lib/explorers/api-produces.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_PRODUCES;
use serde_json::{Value, json};

pub fn exploreApiProducesMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_PRODUCES).cloned()
}

pub fn exploreGlobalApiProducesMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_PRODUCES)
        .map(|produces| json!({ "produces": produces }))
}
