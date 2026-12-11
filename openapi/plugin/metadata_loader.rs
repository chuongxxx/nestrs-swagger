//! Port map for upstream `lib/plugin/metadata-loader.ts`.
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
pub struct MetadataLoader {
    pub metadata: Value,
}
impl MetadataLoader {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn applyMetadata(&mut self, metadata: Value) -> Value {
        self.metadata = metadata;
        self.metadata.clone()
    }

    pub fn runHooks(&self) -> Value {
        self.metadata
            .get("hooks")
            .and_then(Value::as_array)
            .map(|hooks| {
                Value::Array(
                    hooks
                        .iter()
                        .filter_map(|hook| hook.get("metadata").cloned())
                        .collect(),
                )
            })
            .unwrap_or_else(|| json!([]))
    }
}
