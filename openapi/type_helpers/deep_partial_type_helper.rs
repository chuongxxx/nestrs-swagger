//! Port map for upstream `lib/type-helpers/deep-partial-type.helper.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub type DeepPartial = Value;
pub fn DeepPartialType(schema: &Value) -> Value {
    let mut schema = schema.clone();
    make_partial_recursive(&mut schema);
    schema
}

fn make_partial_recursive(schema: &mut Value) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    object.remove("required");
    if let Some(properties) = object.get_mut("properties").and_then(Value::as_object_mut) {
        for property in properties.values_mut() {
            make_partial_recursive(property);
        }
    }
    if let Some(items) = object.get_mut("items") {
        make_partial_recursive(items);
    }
    for key in ["allOf", "oneOf", "anyOf"] {
        if let Some(values) = object.get_mut(key).and_then(Value::as_array_mut) {
            for value in values {
                make_partial_recursive(value);
            }
        }
    }
}
