//! Port of upstream `lib/utils/reverse-object-keys.util.ts`.
#![allow(non_snake_case)]

use serde_json::{Map, Value};

pub fn reverse_object_keys(original_object: &Value) -> Value {
    let Value::Object(map) = original_object else {
        return original_object.clone();
    };

    let mut reversed = Map::new();
    for (key, value) in map.iter().rev() {
        reversed.insert(key.clone(), value.clone());
    }

    Value::Object(reversed)
}

pub fn reverseObjectKeys(original_object: &Value) -> Value {
    reverse_object_keys(original_object)
}
