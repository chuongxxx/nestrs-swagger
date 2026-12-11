//! Port map for upstream `lib/plugin/compiler-plugin.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde_json::{Value, json};

pub fn before(options: Value) -> Value {
    json!({
        "transform": "before",
        "options": options
    })
}
