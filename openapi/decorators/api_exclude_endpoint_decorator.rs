//! Explicit metadata builder for upstream `lib/decorators/api-exclude-endpoint.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;
use serde_json::json;

use super::helpers::{API_EXCLUDE_ENDPOINT, record};

pub fn ApiExcludeEndpoint(disable: Option<bool>) -> Value {
    record(
        API_EXCLUDE_ENDPOINT,
        json!({ "disable": disable.unwrap_or(true) }),
    )
}
