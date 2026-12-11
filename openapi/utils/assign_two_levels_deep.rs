//! Port of upstream `lib/utils/assign-two-levels-deep.ts`.
#![allow(non_snake_case)]

use serde_json::{Map, Value};

pub fn assign_two_levels_deep(dest: &mut Value, args: &[Value]) -> Value {
    if !dest.is_object() {
        *dest = Value::Object(Map::new());
    }

    let Value::Object(dest_map) = dest else {
        unreachable!("dest is normalized to an object");
    };

    for arg in args {
        let Value::Object(arg_map) = arg else {
            continue;
        };

        for (key, value) in arg_map {
            let mut merged = match dest_map.get(key) {
                Some(Value::Object(existing)) => existing.clone(),
                _ => Map::new(),
            };

            if let Value::Object(value_map) = value {
                for (inner_key, inner_value) in value_map {
                    merged.insert(inner_key.clone(), inner_value.clone());
                }
            }

            dest_map.insert(key.clone(), Value::Object(merged));
        }
    }

    dest.clone()
}

pub fn assignTwoLevelsDeep(dest: &mut Value, args: &[Value]) -> Value {
    assign_two_levels_deep(dest, args)
}
