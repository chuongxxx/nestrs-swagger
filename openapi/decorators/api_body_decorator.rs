//! Explicit metadata builder for upstream `lib/decorators/api-body.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{normalize_type_array, option_with_in, parameter_record};

pub type ApiBodyOptions = Value;

pub fn ApiBody(options: ApiBodyOptions) -> Value {
    let options = normalize_type_array(options);
    parameter_record(option_with_in(
        options,
        "body",
        json!({ "type": "string", "required": true }),
    ))
}
