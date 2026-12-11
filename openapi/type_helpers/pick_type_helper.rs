//! Port map for upstream `lib/type-helpers/pick-type.helper.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn PickType(schema: &Value, keys: impl IntoIterator<Item = impl AsRef<str>>) -> Value {
    let keys: Vec<String> = keys
        .into_iter()
        .map(|key| key.as_ref().to_string())
        .collect();
    let mut picked = schema.clone();
    if let Some(properties) = picked.get_mut("properties").and_then(Value::as_object_mut) {
        properties.retain(|key, _| keys.iter().any(|wanted| wanted == key));
    }
    if let Some(required) = picked.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|value| {
            value
                .as_str()
                .is_some_and(|key| keys.iter().any(|wanted| wanted == key))
        });
    }
    picked
}
