//! Explicit metadata builders for upstream `lib/decorators/api-property.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_MODEL_PROPERTIES, normalize_type_array, object_from, record};

pub type ApiPropertyOptions = Value;
pub type ApiPropertyCommonOptions = Value;

pub fn ApiProperty(options: Option<ApiPropertyOptions>) -> Value {
    createApiPropertyDecorator(options.unwrap_or_else(|| json!({})), true)
}

pub fn ApiPropertyOptional(options: Option<ApiPropertyOptions>) -> Value {
    let mut object = object_from(options.unwrap_or_else(|| json!({})));
    object.insert("required".to_string(), json!(false));
    createApiPropertyDecorator(Value::Object(object), true)
}

pub fn ApiResponseProperty(options: Option<ApiPropertyOptions>) -> Value {
    let mut object = object_from(options.unwrap_or_else(|| json!({})));
    object.insert("readOnly".to_string(), json!(true));
    createApiPropertyDecorator(Value::Object(object), true)
}

pub fn createApiPropertyDecorator(options: ApiPropertyOptions, _override_existing: bool) -> Value {
    let mut options = normalize_type_array(options);
    normalize_enum_array(&mut options);
    record(API_MODEL_PROPERTIES, options)
}

fn normalize_enum_array(options: &mut Value) {
    let Value::Object(object) = options else {
        return;
    };
    let is_array = object
        .get("isArray")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if is_array {
        if let Some(enum_values) = object.remove("enum") {
            let enum_type = enum_type(&enum_values);
            object.insert("type".to_string(), json!("array"));
            object.insert(
                "items".to_string(),
                json!({ "type": enum_type, "enum": enum_values }),
            );
        }
    }
}

fn enum_type(values: &Value) -> &'static str {
    match values {
        Value::Array(values) if values.iter().all(Value::is_number) => "number",
        _ => "string",
    }
}
