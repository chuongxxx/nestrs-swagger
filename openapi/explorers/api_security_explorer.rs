//! Port map for upstream `lib/explorers/api-security.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_SECURITY;
use serde_json::{Value, json};

pub fn exploreApiSecurityMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_SECURITY).cloned()
}

pub fn exploreGlobalApiSecurityMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_SECURITY)
        .map(|security| json!({ "security": security }))
}
