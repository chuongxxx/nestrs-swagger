//! Port map for upstream `lib/utils/enum.utils.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

pub fn getEnumValues(enum_type: &Value) -> Value {
    match enum_type {
        Value::Array(values) => Value::Array(values.clone()),
        Value::Object(object) => {
            let numeric_values: Vec<String> = object
                .values()
                .filter_map(Value::as_i64)
                .map(|value| value.to_string())
                .collect();
            Value::Array(
                object
                    .iter()
                    .filter(|(key, _)| !numeric_values.iter().any(|value| value == *key))
                    .map(|(_, value)| value.clone())
                    .collect(),
            )
        }
        _ => json!([]),
    }
}

pub fn getEnumType(values: &Value) -> &'static str {
    let values = values.as_array().map(Vec::as_slice).unwrap_or(&[]);
    if values.iter().any(Value::is_string) {
        "string"
    } else if values.iter().any(Value::is_boolean) {
        "boolean"
    } else {
        "number"
    }
}

pub fn addEnumArraySchema(param_definition: &mut Value, decorator_options: &Value) {
    let enum_values = getEnumValues(&decorator_options["enum"]);
    let enum_type = getEnumType(&enum_values);
    let param = ensure_object(param_definition);
    param.remove("isArray");
    param.insert("schema".to_string(), json!({}));
    param["schema"] = json!({
        "type": "array",
        "items": {
            "type": enum_type,
            "enum": enum_values,
        }
    });
    if let Some(enum_name) = decorator_options.get("enumName").filter(|v| !v.is_null()) {
        param.insert("enumName".to_string(), enum_name.clone());
    }
    if let Some(enum_schema) = decorator_options.get("enumSchema").filter(|v| !v.is_null()) {
        param.insert("enumSchema".to_string(), enum_schema.clone());
    }
}

pub fn addEnumSchema(param_definition: &mut Value, decorator_options: &Value) {
    let enum_values = getEnumValues(&decorator_options["enum"]);
    let enum_type = getEnumType(&enum_values);
    let param = ensure_object(param_definition);
    param.insert(
        "schema".to_string(),
        json!({
            "enum": enum_values,
            "type": enum_type,
        }),
    );
    if let Some(enum_name) = decorator_options.get("enumName").filter(|v| !v.is_null()) {
        param.insert("enumName".to_string(), enum_name.clone());
    }
    if let Some(enum_schema) = decorator_options.get("enumSchema").filter(|v| !v.is_null()) {
        param.insert("enumSchema".to_string(), enum_schema.clone());
    }
}

pub fn isEnumArray(obj: &Value) -> bool {
    obj.get("isArray").and_then(Value::as_bool).unwrap_or(false)
        && obj.get("enum").is_some_and(|value| !value.is_null())
}

pub fn isEnumDefined(obj: &Value) -> bool {
    obj.get("enum").is_some_and(|value| !value.is_null())
}

pub fn isEnumMetadata(metadata: &Value) -> bool {
    isEnumDefined(metadata)
        || (metadata
            .get("isArray")
            .and_then(Value::as_bool)
            .unwrap_or(false)
            && metadata
                .pointer("/items/enum")
                .is_some_and(|value| !value.is_null()))
}

fn ensure_object(value: &mut Value) -> &mut serde_json::Map<String, Value> {
    if !value.is_object() {
        *value = json!({});
    }
    value.as_object_mut().expect("object just initialized")
}
