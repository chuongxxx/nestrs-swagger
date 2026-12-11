//! Port map for upstream `lib/services/response-object-factory.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type FactoriesNeededByResponseFactory = Value;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResponseObjectFactory {
    pub metadata: Value,
}
impl ResponseObjectFactory {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
}
