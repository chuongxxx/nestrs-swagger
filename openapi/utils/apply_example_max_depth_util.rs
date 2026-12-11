//! Port of upstream `lib/utils/apply-example-max-depth.util.ts`.
#![allow(non_snake_case)]

use serde_json::Value;

pub fn apply_example_max_depth(schemas: &mut Value, global_max_depth: Option<usize>) {
    let Value::Object(map) = schemas else {
        return;
    };

    for schema in map.values_mut() {
        walk_schema(schema, global_max_depth);
    }
}

pub fn applyExampleMaxDepth(schemas: &mut Value, global_max_depth: Option<usize>) {
    apply_example_max_depth(schemas, global_max_depth);
}

fn walk_schema(schema: &mut Value, global_max_depth: Option<usize>) {
    let Value::Object(map) = schema else {
        return;
    };

    let per_schema_max = map
        .get("exampleMaxDepth")
        .and_then(Value::as_u64)
        .map(|value| value as usize);
    let effective_max = per_schema_max.or(global_max_depth);

    if let Some(max_depth) = effective_max {
        if let Some(example) = map.get_mut("example") {
            trim_example_value(example, max_depth);
        }

        if let Some(Value::Array(examples)) = map.get_mut("examples") {
            for example in examples {
                trim_example_value(example, max_depth);
            }
        }
    }

    map.shift_remove("exampleMaxDepth");

    if let Some(properties) = map.get_mut("properties").and_then(Value::as_object_mut) {
        for property in properties.values_mut() {
            walk_schema(property, global_max_depth);
        }
    }

    if let Some(items) = map.get_mut("items") {
        walk_schema(items, global_max_depth);
    }

    for key in ["allOf", "oneOf", "anyOf"] {
        if let Some(Value::Array(combinator)) = map.get_mut(key) {
            for sub_schema in combinator {
                walk_schema(sub_schema, global_max_depth);
            }
        }
    }

    if let Some(additional_properties) = map.get_mut("additionalProperties") {
        if additional_properties.is_object() {
            walk_schema(additional_properties, global_max_depth);
        }
    }
}

fn trim_example_value(value: &mut Value, remaining_depth: usize) {
    if !(value.is_array() || value.is_object()) {
        return;
    }

    if remaining_depth == 0 {
        *value = if value.is_array() {
            Value::Array(Vec::new())
        } else {
            Value::Object(Default::default())
        };
        return;
    }

    match value {
        Value::Array(items) => {
            for item in items {
                trim_example_value(item, remaining_depth - 1);
            }
        }
        Value::Object(map) => {
            for child in map.values_mut() {
                trim_example_value(child, remaining_depth - 1);
            }
        }
        _ => {}
    }
}
