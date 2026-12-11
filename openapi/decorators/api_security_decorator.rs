//! Explicit metadata builder for upstream `lib/decorators/api-security.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_SECURITY, array_record};

pub fn ApiSecurity(name: impl Into<Value>, requirements: Vec<String>) -> Value {
    match name.into() {
        Value::String(name) => array_record(API_SECURITY, vec![json!({ name: requirements })]),
        Value::Object(requirement) => array_record(API_SECURITY, vec![Value::Object(requirement)]),
        other => array_record(API_SECURITY, vec![other]),
    }
}
