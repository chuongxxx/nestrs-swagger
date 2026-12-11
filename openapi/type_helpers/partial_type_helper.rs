//! Port map for upstream `lib/type-helpers/partial-type.helper.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

pub fn PartialType(schema: &Value) -> Value {
    let mut schema = schema.clone();
    if let Some(object) = schema.as_object_mut() {
        object.remove("required");
    }
    schema
}
