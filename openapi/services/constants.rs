//! Port map for upstream `lib/services/constants.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

pub const BUILT_IN_TYPES_LIST: &[&str] = &["String", "Boolean", "Number", "Object", "Array"];

pub fn BUILT_IN_TYPES() -> Value {
    json!(BUILT_IN_TYPES_LIST)
}
