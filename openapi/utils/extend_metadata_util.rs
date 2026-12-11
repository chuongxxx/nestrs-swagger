//! Port map for upstream `lib/utils/extend-metadata.util.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn extendMetadata(metadata: Value, existing_metadata: Option<Value>) -> Value {
    let Some(existing_metadata) = existing_metadata else {
        return metadata;
    };
    let mut merged = match existing_metadata {
        Value::Array(values) => values,
        value => vec![value],
    };
    match metadata {
        Value::Array(values) => merged.extend(values),
        value => merged.push(value),
    }
    Value::Array(merged)
}
