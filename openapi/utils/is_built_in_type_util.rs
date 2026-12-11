//! Port map for upstream `lib/utils/is-built-in-type.util.ts`.
#![allow(non_snake_case, dead_code)]

pub fn isBuiltInType(type_name: &str) -> bool {
    matches!(
        type_name,
        "String"
            | "Number"
            | "Boolean"
            | "Array"
            | "Object"
            | "string"
            | "number"
            | "boolean"
            | "array"
            | "object"
            | "integer"
    )
}
