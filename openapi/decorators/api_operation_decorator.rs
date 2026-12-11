//! Explicit metadata builder for upstream `lib/decorators/api-operation.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_OPERATION, merge_object, record};

pub type ApiOperationOptions = Value;

pub fn ApiOperation(options: ApiOperationOptions) -> Value {
    record(
        API_OPERATION,
        merge_object(json!({ "summary": "" }), options),
    )
}
