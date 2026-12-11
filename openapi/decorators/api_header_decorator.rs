//! Explicit metadata builders for upstream `lib/decorators/api-header.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_HEADERS, array_record, object_from, parameter_record};

pub type ApiHeaderOptions = Value;

pub fn ApiHeader(options: ApiHeaderOptions) -> Value {
    parameter_record(header_parameter(options))
}

pub fn ApiHeaders(headers: Vec<ApiHeaderOptions>) -> Value {
    array_record(
        API_HEADERS,
        headers.into_iter().map(header_parameter).collect(),
    )
}

fn header_parameter(options: Value) -> Value {
    let mut parameter = object_from(options);
    parameter
        .entry("name".to_string())
        .or_insert_with(|| json!(""));
    parameter.insert("in".to_string(), json!("header"));
    if !parameter.contains_key("content") && !parameter.contains_key("schema") {
        parameter.insert("schema".to_string(), json!({ "type": "string" }));
    }
    Value::Object(parameter)
}
