//! Port map for upstream `lib/type-helpers/intersection-type.helper.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

pub fn IntersectionType(schemas: impl IntoIterator<Item = Value>) -> Value {
    let mut output = json!({
        "type": "object",
        "properties": {},
        "required": []
    });
    for schema in schemas {
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            output["properties"]
                .as_object_mut()
                .expect("properties object")
                .extend(properties.clone());
        }
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            let output_required = output["required"].as_array_mut().expect("required array");
            for value in required {
                if !output_required.iter().any(|existing| existing == value) {
                    output_required.push(value.clone());
                }
            }
        }
    }
    output
}
