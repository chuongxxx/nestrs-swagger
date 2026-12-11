//! Port map for upstream `lib/explorers/api-use-tags.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_TAGS;
use serde_json::{Value, json};

pub fn exploreApiTagsMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_TAGS).cloned()
}

pub fn exploreGlobalApiTagsMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_TAGS).map(|tags| json!({ "tags": tags }))
}
