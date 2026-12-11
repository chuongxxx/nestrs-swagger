//! Port of upstream `lib/utils/sort-object-lexicographically.ts`.
#![allow(non_snake_case)]

use serde_json::{Map, Value};

pub fn sort_object_lexicographically(obj: &Value) -> Value {
    let Value::Object(map) = obj else {
        return obj.clone();
    };

    let mut keys = map.keys().collect::<Vec<_>>();
    keys.sort();

    let mut sorted = Map::new();
    for key in keys {
        if let Some(value) = map.get(key) {
            sorted.insert(key.clone(), value.clone());
        }
    }

    Value::Object(sorted)
}

pub fn sortObjectLexicographically(obj: &Value) -> Value {
    sort_object_lexicographically(obj)
}
