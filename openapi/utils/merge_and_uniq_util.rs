//! Port of upstream `lib/utils/merge-and-uniq.util.ts`.
#![allow(non_snake_case)]

use serde_json::Value;

pub fn merge_and_uniq(a: &Value, b: &Value) -> Value {
    let merged = merge_value(a, b);
    uniq_value(merged)
}

pub fn mergeAndUniq(a: &Value, b: &Value) -> Value {
    merge_and_uniq(a, b)
}

fn merge_value(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Array(left), Value::Array(right)) => {
            let mut merged = left.clone();
            for (index, value) in right.iter().enumerate() {
                if let Some(existing) = merged.get(index) {
                    let existing = existing.clone();
                    merged[index] = merge_value(&existing, value);
                } else {
                    merged.push(value.clone());
                }
            }
            Value::Array(merged)
        }
        (Value::Object(left), Value::Object(right)) => {
            let mut merged = left.clone();
            for (key, value) in right {
                let next = merged
                    .get(key)
                    .map(|existing| merge_value(existing, value))
                    .unwrap_or_else(|| value.clone());
                merged.insert(key.clone(), next);
            }
            Value::Object(merged)
        }
        (_, right) => right.clone(),
    }
}

fn uniq_value(value: Value) -> Value {
    let Value::Array(items) = value else {
        return value;
    };

    let mut unique = Vec::with_capacity(items.len());
    for item in items {
        if !unique.contains(&item) {
            unique.push(item);
        }
    }

    Value::Array(unique)
}
