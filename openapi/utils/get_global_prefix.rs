//! Port map for upstream `lib/utils/get-global-prefix.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde_json::Value;

pub fn getGlobalPrefix(app: &Value) -> String {
    app.pointer("/config/globalPrefix")
        .or_else(|| app.pointer("/config/global_prefix"))
        .or_else(|| app.pointer("/globalPrefix"))
        .or_else(|| app.pointer("/global_prefix"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

pub fn get_global_prefix(app: &Value) -> String {
    getGlobalPrefix(app)
}
