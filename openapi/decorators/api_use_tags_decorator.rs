//! Explicit metadata builder for upstream `lib/decorators/api-use-tags.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_TAGS, array_record};

pub fn ApiTags<I, T>(tags: I) -> Value
where
    I: IntoIterator<Item = T>,
    T: Into<Value>,
{
    let normalized = tags
        .into_iter()
        .map(|tag| match tag.into() {
            Value::Object(mut object) => object.remove("name").unwrap_or(Value::Object(object)),
            value => value,
        })
        .collect();
    array_record(API_TAGS, normalized)
}

pub fn ApiTag(name: impl Into<String>) -> Value {
    json!(name.into())
}
