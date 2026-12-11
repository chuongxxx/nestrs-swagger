//! Port map for upstream `lib/plugin/visitors/controller-class.visitor.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::plugin::utils::plugin_utils::convertPath;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ControllerClassVisitor {
    pub metadata: Value,
}
impl ControllerClassVisitor {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn isParameterOptional(&self, parameter: &Value) -> bool {
        parameter
            .get("required")
            .and_then(Value::as_bool)
            .is_some_and(|required| !required)
            || parameter
                .get("questionToken")
                .and_then(Value::as_bool)
                .unwrap_or(false)
    }

    pub fn isSuccessOrRedirectApiResponseArg(&self, response: &Value) -> bool {
        response
            .get("status")
            .and_then(Value::as_u64)
            .is_some_and(|status| (200..400).contains(&status))
    }

    pub fn normalizeImportPath(&self, import_path: &str) -> String {
        convertPath(import_path)
    }
}
