//! Port map for upstream `lib/utils/is-date-ctor.util.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde_json::Value;

pub fn isDateCtor(type_ref: &Value) -> bool {
    match type_ref {
        Value::String(name) => name == "Date",
        Value::Object(object) => object
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| name == "Date"),
        _ => false,
    }
}

pub fn is_date_ctor(type_name: &str) -> bool {
    type_name == "Date"
}
