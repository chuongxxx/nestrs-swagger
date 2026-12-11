//! Port map for upstream `lib/plugin/visitors/readonly.visitor.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReadonlyVisitor {
    pub metadata: Value,
}
impl ReadonlyVisitor {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
}
