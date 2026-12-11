//! Port map for upstream `lib/type-helpers/mapped-types.utils.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn clonePluginMetadataFactory(metadata: &Value) -> Value {
    metadata.clone()
}
