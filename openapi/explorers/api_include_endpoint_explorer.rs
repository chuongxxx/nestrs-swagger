//! Port map for upstream `lib/explorers/api-include-endpoint.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_INCLUDE_ENDPOINT;
use serde_json::Value;

pub fn exploreApiIncludeEndpointMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_INCLUDE_ENDPOINT).cloned()
}
