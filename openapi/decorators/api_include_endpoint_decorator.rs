//! Explicit metadata builder for upstream `lib/decorators/api-include-endpoint.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_INCLUDE_ENDPOINT, record};

pub fn ApiIncludeEndpoint(disable: Option<bool>) -> Value {
    record(
        API_INCLUDE_ENDPOINT,
        json!({ "disable": disable.unwrap_or(true) }),
    )
}
