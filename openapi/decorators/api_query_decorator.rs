//! Explicit metadata builder for upstream `lib/decorators/api-query.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::api_param_decorator::normalize_parameter_schema;
use super::helpers::{normalize_type_array, option_with_in, parameter_record};

pub type ApiQueryOptions = Value;
pub type ApiQueryMetadata = Value;

pub fn ApiQuery(options: ApiQueryOptions) -> Value {
    let options = normalize_type_array(options);
    let mut parameter = super::helpers::object_from(option_with_in(
        options,
        "query",
        json!({ "name": "", "required": true }),
    ));
    normalize_parameter_schema(&mut parameter);
    parameter_record(Value::Object(parameter))
}
