//! Port map for upstream `lib/plugin/visitors/model-class.visitor.ts`.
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
pub struct ModelClassVisitor {
    pub metadata: Value,
}
impl ModelClassVisitor {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn clonePrimitiveLiteral(&self, value: &Value) -> Value {
        match value {
            Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Null => value.clone(),
            _ => Value::Null,
        }
    }

    pub fn createTypePropertyAssignments(&self, type_name: &str, is_array: bool) -> Value {
        json!({
            "type": type_name,
            "isArray": is_array
        })
    }

    pub fn getInitializerPrimitiveTypeName(&self, initializer: &Value) -> Option<&'static str> {
        match initializer {
            Value::Bool(_) => Some("Boolean"),
            Value::Number(_) => Some("Number"),
            Value::String(_) => Some("String"),
            _ => None,
        }
    }

    pub fn isEachOptionEnabled(&self, options: &Value) -> bool {
        options
            .get("each")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn normalizeImportPath(&self, import_path: &str) -> String {
        convertPath(import_path)
    }
}
