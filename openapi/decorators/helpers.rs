//! Explicit metadata builders for upstream `lib/decorators/helpers.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Map, Value, json};

pub const API_OPERATION: &str = "swagger/apiOperation";
pub const API_RESPONSE: &str = "swagger/apiResponse";
pub const API_PRODUCES: &str = "swagger/apiProduces";
pub const API_CONSUMES: &str = "swagger/apiConsumes";
pub const API_TAGS: &str = "swagger/apiUseTags";
pub const API_PARAMETERS: &str = "swagger/apiParameters";
pub const API_HEADERS: &str = "swagger/apiHeaders";
pub const API_MODEL_PROPERTIES: &str = "swagger/apiModelProperties";
pub const API_MODEL_PROPERTIES_ARRAY: &str = "swagger/apiModelPropertiesArray";
pub const API_SECURITY: &str = "swagger/apiSecurity";
pub const API_EXCLUDE_ENDPOINT: &str = "swagger/apiExcludeEndpoint";
pub const API_INCLUDE_ENDPOINT: &str = "swagger/apiIncludeEndpoint";
pub const API_EXCLUDE_CONTROLLER: &str = "swagger/apiExcludeController";
pub const API_SCHEMA: &str = "swagger/apiSchema";

pub fn record(key: &str, metadata: Value) -> Value {
    json!({ key: metadata })
}

pub fn array_record(key: &str, values: Vec<Value>) -> Value {
    record(key, Value::Array(values))
}

pub fn parameter_record(parameter: Value) -> Value {
    array_record(API_PARAMETERS, vec![parameter])
}

pub fn clean(value: Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .filter_map(|(key, value)| {
                    let value = clean(value);
                    (!value.is_null()).then_some((key, value))
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.into_iter().map(clean).collect()),
        other => other,
    }
}

pub fn object_from(value: Value) -> Map<String, Value> {
    match clean(value) {
        Value::Object(object) => object,
        _ => Map::new(),
    }
}

pub fn merge_object(defaults: Value, options: Value) -> Value {
    let mut merged = object_from(defaults);
    merged.extend(object_from(options));
    Value::Object(merged)
}

pub fn with_field(mut value: Value, key: &str, field: Value) -> Value {
    if field.is_null() {
        return value;
    }
    if let Value::Object(object) = &mut value {
        object.insert(key.to_string(), clean(field));
    }
    value
}

pub fn option_with_in(options: Value, location: &str, defaults: Value) -> Value {
    let mut parameter = object_from(merge_object(defaults, options));
    parameter.insert("in".to_string(), Value::String(location.to_string()));
    Value::Object(parameter)
}

pub fn normalize_type_array(mut options: Value) -> Value {
    if let Value::Object(object) = &mut options {
        let is_array = object
            .get("isArray")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !is_array {
            if let Some(Value::Array(types)) = object.get_mut("type") {
                if let Some(first) = types.first().cloned() {
                    object.insert("type".to_string(), first);
                    object.insert("isArray".to_string(), Value::Bool(true));
                }
            }
        }
    }
    clean(options)
}

pub fn string_values<I, T>(values: I) -> Vec<Value>
where
    I: IntoIterator<Item = T>,
    T: Into<String>,
{
    values
        .into_iter()
        .map(|value| json!(value.into()))
        .collect()
}

pub fn createClassDecorator(metadata_key: &str, metadata: Value) -> Value {
    record(metadata_key, metadata)
}

pub fn createMethodDecorator(metadata_key: &str, metadata: Value) -> Value {
    record(metadata_key, clean(metadata))
}

pub fn createMixedDecorator(metadata_key: &str, metadata: Value) -> Value {
    record(metadata_key, clean(metadata))
}

pub fn createParamDecorator(metadata: Value, initial: Value) -> Value {
    parameter_record(merge_object(initial, metadata))
}

pub fn createPropertyDecorator(metadata_key: &str, metadata: Value) -> Value {
    record(metadata_key, clean(metadata))
}

pub fn getTypeIsArrayTuple(input: Value, is_array_flag: bool) -> Value {
    if is_array_flag {
        return json!([input, true]);
    }
    match input {
        Value::Array(values) => json!([values.first().cloned().unwrap_or(Value::Null), true]),
        other => json!([other, false]),
    }
}
