//! Explicit metadata builder for upstream `lib/decorators/api-exclude-controller.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::helpers::{API_EXCLUDE_CONTROLLER, array_record};

pub fn ApiExcludeController(disable: Option<bool>) -> Value {
    array_record(
        API_EXCLUDE_CONTROLLER,
        vec![Value::Bool(disable.unwrap_or(true))],
    )
}
