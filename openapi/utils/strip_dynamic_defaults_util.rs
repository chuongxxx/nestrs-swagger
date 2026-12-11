//! Port map for upstream `lib/utils/strip-dynamic-defaults.util.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn stripDynamicDefaults(schemas: &mut Value) {
    if let Some(object) = schemas.as_object_mut() {
        for schema in object.values_mut() {
            strip_from_schema(schema);
        }
    }
}

fn strip_from_schema(schema: &mut Value) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    if object.get("default").is_some_and(is_dynamic_default) {
        object.remove("default");
    }
    if let Some(properties) = object.get_mut("properties").and_then(Value::as_object_mut) {
        for prop in properties.values_mut() {
            strip_from_schema(prop);
        }
    }
    if let Some(items) = object.get_mut("items") {
        strip_from_schema(items);
    }
    for key in ["allOf", "oneOf", "anyOf"] {
        if let Some(values) = object.get_mut(key).and_then(Value::as_array_mut) {
            for value in values {
                strip_from_schema(value);
            }
        }
    }
}

fn is_dynamic_default(value: &Value) -> bool {
    value
        .as_object()
        .and_then(|object| object.get("__dynamicDefault"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}
