//! Port map for upstream `lib/explorers/api-parameters.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_PARAMETERS;
use serde_json::{Value, json};

pub fn exploreApiParametersMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_PARAMETERS)
        .cloned()
        .map(|parameters| json!({ "parameters": parameters }))
}
