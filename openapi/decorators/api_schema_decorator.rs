//! Explicit metadata builder for upstream `lib/decorators/api-schema.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::helpers::{API_SCHEMA, array_record, clean};

pub type ApiSchemaOptions = Value;

pub fn ApiSchema(options: Option<ApiSchemaOptions>) -> Value {
    array_record(API_SCHEMA, vec![options.map(clean).unwrap_or(Value::Null)])
}
