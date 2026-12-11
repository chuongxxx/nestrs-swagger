//! Port map for upstream `lib/plugin/utils/ast-utils.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

pub fn createBooleanLiteral(value: bool) -> Value {
    Value::Bool(value)
}

pub fn createPrimitiveLiteral(value: &Value) -> Value {
    match value {
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Null => value.clone(),
        _ => Value::Null,
    }
}

pub fn createLiteralFromAnyValue(value: &Value) -> Value {
    match value {
        Value::Array(values) => {
            Value::Array(values.iter().map(createLiteralFromAnyValue).collect())
        }
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, value)| (key.clone(), createLiteralFromAnyValue(value)))
                .collect(),
        ),
        primitive => createPrimitiveLiteral(primitive),
    }
}

pub fn getText(node: &Value) -> String {
    node.get("text")
        .and_then(Value::as_str)
        .or_else(|| node.get("name").and_then(Value::as_str))
        .or_else(|| node.as_str())
        .unwrap_or_default()
        .to_string()
}

pub fn getDecoratorName(decorator: &Value) -> String {
    decorator
        .get("name")
        .and_then(Value::as_str)
        .or_else(|| {
            decorator
                .pointer("/expression/name")
                .and_then(Value::as_str)
        })
        .or_else(|| decorator.get("expression").and_then(Value::as_str))
        .unwrap_or_default()
        .to_string()
}

pub fn getDecoratorArguments(decorator: &Value) -> Value {
    decorator
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!([]))
}

pub fn getTypeArguments(type_descriptor: &Value) -> Value {
    type_descriptor
        .get("typeArguments")
        .cloned()
        .or_else(|| type_descriptor.get("aliasTypeArguments").cloned())
        .unwrap_or_else(|| json!([]))
}

pub fn getDefaultTypeFormatFlags() -> u32 {
    0
}

pub fn hasFlag(type_descriptor: &Value, flag: &str) -> bool {
    type_descriptor
        .get("flags")
        .and_then(Value::as_array)
        .is_some_and(|flags| flags.iter().any(|value| value.as_str() == Some(flag)))
        || type_descriptor.get("flag").and_then(Value::as_str) == Some(flag)
}

pub fn hasObjectFlag(type_descriptor: &Value, flag: &str) -> bool {
    type_descriptor
        .get("objectFlags")
        .and_then(Value::as_array)
        .is_some_and(|flags| flags.iter().any(|value| value.as_str() == Some(flag)))
}

fn intrinsic(type_descriptor: &Value) -> Option<&str> {
    type_descriptor
        .get("intrinsicName")
        .and_then(Value::as_str)
        .or_else(|| type_descriptor.get("kind").and_then(Value::as_str))
        .or_else(|| type_descriptor.get("text").and_then(Value::as_str))
}

pub fn isArray(type_descriptor: &Value) -> bool {
    type_descriptor
        .get("isArray")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || intrinsic(type_descriptor).is_some_and(|value| value.starts_with("Array<"))
}

pub fn isBigInt(type_descriptor: &Value) -> bool {
    matches!(intrinsic(type_descriptor), Some("bigint" | "BigInt"))
}

pub fn isBoolean(type_descriptor: &Value) -> bool {
    matches!(intrinsic(type_descriptor), Some("boolean" | "Boolean"))
}

pub fn isBooleanLiteral(type_descriptor: &Value) -> bool {
    type_descriptor.as_bool().is_some()
        || matches!(
            intrinsic(type_descriptor),
            Some("true" | "false" | "TrueKeyword" | "FalseKeyword")
        )
}

pub fn isEnum(type_descriptor: &Value) -> bool {
    type_descriptor
        .get("isEnum")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || hasFlag(type_descriptor, "Enum")
}

pub fn isEnumLiteral(type_descriptor: &Value) -> bool {
    hasFlag(type_descriptor, "EnumLiteral")
}

pub fn isInterface(type_descriptor: &Value) -> bool {
    type_descriptor
        .get("isInterface")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || hasObjectFlag(type_descriptor, "Interface")
}

pub fn isNumber(type_descriptor: &Value) -> bool {
    matches!(intrinsic(type_descriptor), Some("number" | "Number"))
        || hasFlag(type_descriptor, "NumberLiteral")
}

pub fn isString(type_descriptor: &Value) -> bool {
    matches!(intrinsic(type_descriptor), Some("string" | "String"))
}

pub fn isStringLiteral(type_descriptor: &Value) -> bool {
    type_descriptor.as_str().is_some() || hasFlag(type_descriptor, "StringLiteral")
}

pub fn isStringMapping(type_descriptor: &Value) -> bool {
    hasFlag(type_descriptor, "StringMapping")
}

pub fn findNullableTypeFromUnion(type_descriptor: &Value) -> Option<Value> {
    type_descriptor
        .get("types")
        .and_then(Value::as_array)?
        .iter()
        .find(|item| matches!(intrinsic(item), Some("null" | "undefined")))
        .cloned()
}

pub fn getMainCommentOfNode(node: &Value) -> Option<String> {
    node.get("comment")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

pub fn getDocComment(node: &Value) -> Option<String> {
    getMainCommentOfNode(node)
}

pub fn getTsDocTagsOfNode(node: &Value) -> Value {
    node.get("tags").cloned().unwrap_or_else(|| json!([]))
}

pub fn getTsDocErrorsOfNode(node: &Value) -> Value {
    node.get("errors").cloned().unwrap_or_else(|| json!([]))
}

pub fn parseCommentDocValue(value: &str) -> Value {
    json!(value.trim())
}

pub fn renderDocNode(node: &Value) -> String {
    getText(node)
}
