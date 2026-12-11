//! Port map for upstream `lib/services/mimetype-content-wrapper.ts`.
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
pub struct MimetypeContentWrapper {
    pub metadata: Value,
}
impl MimetypeContentWrapper {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
}
