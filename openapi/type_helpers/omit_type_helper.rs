//! Port map for upstream `lib/type-helpers/omit-type.helper.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn OmitType(schema: &Value, keys: impl IntoIterator<Item = impl AsRef<str>>) -> Value {
    let keys: Vec<String> = keys
        .into_iter()
        .map(|key| key.as_ref().to_string())
        .collect();
    let mut omitted = schema.clone();
    if let Some(properties) = omitted.get_mut("properties").and_then(Value::as_object_mut) {
        for key in &keys {
            properties.remove(key);
        }
    }
    if let Some(required) = omitted.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|value| {
            !value
                .as_str()
                .is_some_and(|key| keys.iter().any(|omitted| omitted == key))
        });
    }
    omitted
}
