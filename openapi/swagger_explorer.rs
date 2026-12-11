//! Port map for upstream `lib/swagger-explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

fn merge_values(left: Value, right: Value) -> Value {
    match (left, right) {
        (Value::Object(mut left), Value::Object(right)) => {
            for (key, right_value) in right {
                let merged = left
                    .remove(&key)
                    .map(|left_value| merge_values(left_value, right_value.clone()))
                    .unwrap_or(right_value);
                left.insert(key, merged);
            }
            Value::Object(left)
        }
        (Value::Array(mut left), Value::Array(right)) => {
            left.extend(right);
            Value::Array(left)
        }
        (_, right) => right,
    }
}

fn normalize_path(path: &str) -> String {
    let mut normalized = format!("/{}", path.trim_matches('/'));
    if normalized != "/" && normalized.ends_with('/') {
        normalized.pop();
    }
    normalized
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerExplorer {
    pub metadata: Value,
}
impl SwaggerExplorer {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn deepMergeMetadata(&self, metadata: &[Value]) -> Value {
        metadata.iter().cloned().fold(json!({}), merge_values)
    }

    pub fn exploreController(&self, controller: &Value) -> Value {
        let global = self.exploreGlobalMetadata(controller);
        let routes = controller
            .get("routes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Value::Array(
            routes
                .into_iter()
                .map(|route| self.generateDenormalizedDocument(&global, &route))
                .collect(),
        )
    }

    pub fn exploreGlobalMetadata(&self, controller: &Value) -> Value {
        controller
            .get("metadata")
            .cloned()
            .unwrap_or_else(|| json!({}))
    }

    pub fn exploreRoutePathAndMethod(&self, route: &Value) -> Value {
        let path = route.get("path").and_then(Value::as_str).unwrap_or("");
        let method = route.get("method").and_then(Value::as_str).unwrap_or("get");
        json!({
            "root": {
                "path": normalize_path(path),
                "method": method.to_ascii_lowercase()
            }
        })
    }

    pub fn generateDenormalizedDocument(&self, global: &Value, route: &Value) -> Value {
        let mut document = merge_values(
            global.clone(),
            route.get("metadata").cloned().unwrap_or_else(|| json!({})),
        );
        let root = self.exploreRoutePathAndMethod(route);
        document = merge_values(document, root);
        self.migrateOperationSchema(document)
    }

    pub fn getNonPathVersion(&self, version: &Value) -> Option<Value> {
        match version {
            Value::String(value) if value != "neutral" => Some(Value::String(value.clone())),
            Value::Array(values) => values
                .iter()
                .find(|value| value.as_str() != Some("neutral"))
                .cloned(),
            _ => None,
        }
    }

    pub fn getOperationId(&self, controller_key: &str, method_key: &str) -> String {
        format!("{}_{}", controller_key, method_key)
    }

    pub fn getRoutePathVersions(&self, route: &Value) -> Value {
        route.get("version").cloned().unwrap_or_else(|| json!([]))
    }

    pub fn getSchemas(&self) -> Value {
        self.metadata
            .pointer("/components/schemas")
            .cloned()
            .unwrap_or_else(|| json!({}))
    }

    pub fn getVersionMetadata(&self, target: &Value) -> Value {
        target.get("version").cloned().unwrap_or(Value::Null)
    }

    pub fn mergeMetadata(&self, global: &Value, local: &Value) -> Value {
        merge_values(global.clone(), local.clone())
    }

    pub fn mergeValues(&self, left: Value, right: Value) -> Value {
        merge_values(left, right)
    }

    pub fn migrateOperationSchema(&self, mut document: Value) -> Value {
        if let Some(object) = document.as_object_mut() {
            if let Some(Value::Object(operation)) = object.remove("operation") {
                for (key, value) in operation {
                    object.entry(key).or_insert(value);
                }
            }
        }
        document
    }

    pub fn reflectControllerPath(&self, controller: &Value) -> String {
        controller
            .get("path")
            .and_then(Value::as_str)
            .map(normalize_path)
            .unwrap_or_else(|| "/".to_string())
    }

    pub fn registerExtraModels(&mut self, models: &[Value]) -> Value {
        let mut components = self.getSchemas().as_object().cloned().unwrap_or_default();
        for model in models {
            if let Some(name) = model.get("name").and_then(Value::as_str) {
                components.insert(name.to_string(), model.clone());
            }
        }
        self.metadata = merge_values(
            self.metadata.clone(),
            json!({ "components": { "schemas": components } }),
        );
        self.metadata.clone()
    }

    pub fn validateRoutePath(&self, path: &str) -> String {
        normalize_path(path)
    }
}
