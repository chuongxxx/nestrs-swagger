//! Explicit metadata builder for upstream `lib/decorators/api-param.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Map, Value, json};

use super::helpers::{object_from, option_with_in, parameter_record};

pub type ApiParamOptions = Value;

pub fn ApiParam(options: ApiParamOptions) -> Value {
    let mut parameter = object_from(option_with_in(
        options,
        "path",
        json!({ "name": "", "required": true }),
    ));
    if let Some(Value::Object(extensions)) = parameter.remove("extensions") {
        for (key, value) in extensions {
            let key = if key.starts_with("x-") {
                key
            } else {
                format!("x-{key}")
            };
            parameter.insert(key, value);
        }
    }
    normalize_parameter_schema(&mut parameter);
    parameter_record(Value::Object(parameter))
}

pub(crate) fn normalize_parameter_schema(parameter: &mut Map<String, Value>) {
    if parameter.contains_key("schema") {
        if let Some(schema) = parameter.get_mut("schema").and_then(Value::as_object_mut) {
            normalize_schema_type(schema);
        }
        return;
    }

    let mut schema = Map::new();
    for key in ["type", "format", "enum", "items", "default", "example"] {
        if let Some(value) = parameter.remove(key) {
            schema.insert(
                key.to_string(),
                if key == "type" {
                    normalize_openapi_type_value(value)
                } else {
                    value
                },
            );
        }
    }

    if !schema.is_empty() {
        parameter.insert("schema".to_string(), Value::Object(schema));
    }
}

fn normalize_schema_type(schema: &mut Map<String, Value>) {
    if let Some(value) = schema.remove("type") {
        schema.insert("type".to_string(), normalize_openapi_type_value(value));
    }
}

fn normalize_openapi_type_value(value: Value) -> Value {
    value
        .as_str()
        .map(normalize_openapi_type)
        .map(Value::String)
        .unwrap_or(value)
}

fn normalize_openapi_type(type_name: &str) -> String {
    match type_name {
        "String" | "str" => "string".to_owned(),
        "Boolean" | "bool" => "boolean".to_owned(),
        "Number" | "f32" | "f64" => "number".to_owned(),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" => "integer".to_owned(),
        "Array" | "Vec" => "array".to_owned(),
        other => other.to_owned(),
    }
}
