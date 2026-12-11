//! Port map for upstream `lib/explorers/api-exclude-controller.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_EXCLUDE_CONTROLLER;
use serde_json::Value;

pub fn exploreApiExcludeControllerMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_EXCLUDE_CONTROLLER).cloned()
}
