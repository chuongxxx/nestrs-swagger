//! Explicit metadata builder for upstream `lib/decorators/api-produces.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::helpers::{API_PRODUCES, array_record, string_values};

pub fn ApiProduces<I, T>(mime_types: I) -> Value
where
    I: IntoIterator<Item = T>,
    T: Into<String>,
{
    array_record(API_PRODUCES, string_values(mime_types))
}
