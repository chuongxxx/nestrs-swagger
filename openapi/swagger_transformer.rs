//! Port map for upstream `lib/swagger-transformer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

fn sorted_object(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut entries: Vec<_> = object.into_iter().collect();
            entries.sort_by(|(left, _), (right, _)| left.cmp(right));
            Value::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (key, sorted_object(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(sorted_object).collect()),
        other => other,
    }
}

fn operation_from_route(route: &Map<String, Value>, root: &Map<String, Value>) -> Value {
    let mut merged = route.clone();
    merged.remove("root");
    for (key, value) in root {
        if !matches!(
            key.as_str(),
            "method" | "path" | "isWebhook" | "webhookName"
        ) {
            merged.insert(key.clone(), value.clone());
        }
    }
    sorted_object(Value::Object(merged))
}

fn insert_route(
    target: &mut Map<String, Value>,
    group_key: String,
    method: String,
    operation: Value,
) {
    let entry = target
        .entry(group_key)
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(methods) = entry {
        methods.insert(method, operation);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerTransformer {
    pub metadata: Value,
}
impl SwaggerTransformer {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn normalizePaths(&self, denormalized_doc: &[Value]) -> Value {
        let mut paths = Map::new();
        let mut webhooks = Map::new();
        let mut webhook_paths = Map::new();

        for doc in denormalized_doc {
            let Some(route) = doc.as_object() else {
                continue;
            };
            let Some(root) = route.get("root").and_then(Value::as_object) else {
                continue;
            };
            let path = root
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let method = root
                .get("method")
                .and_then(Value::as_str)
                .unwrap_or("get")
                .to_string();
            let operation = operation_from_route(route, root);
            if root
                .get("isWebhook")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                let webhook_name = root
                    .get("webhookName")
                    .and_then(Value::as_str)
                    .unwrap_or(&path)
                    .to_string();
                insert_route(
                    &mut webhooks,
                    webhook_name,
                    method.clone(),
                    operation.clone(),
                );
                insert_route(&mut webhook_paths, path, method, operation);
            } else {
                insert_route(&mut paths, path, method, operation);
            }
        }

        let mut result = Map::new();
        result.insert("paths".to_string(), sorted_object(Value::Object(paths)));
        if !webhooks.is_empty() {
            result.insert(
                "webhooks".to_string(),
                sorted_object(Value::Object(webhooks)),
            );
        }
        if !webhook_paths.is_empty() {
            result.insert(
                "webhookPaths".to_string(),
                sorted_object(Value::Object(webhook_paths)),
            );
        }
        Value::Object(result)
    }
}
