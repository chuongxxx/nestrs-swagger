//! Port map for upstream `lib/utils/is-body-parameter.util.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn isBodyParameter(param: &Value) -> bool {
    param.get("in").and_then(Value::as_str) == Some("body")
}
