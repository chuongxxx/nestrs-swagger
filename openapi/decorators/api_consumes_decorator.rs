//! Explicit metadata builder for upstream `lib/decorators/api-consumes.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::helpers::{API_CONSUMES, array_record, string_values};

pub fn ApiConsumes<I, T>(mime_types: I) -> Value
where
    I: IntoIterator<Item = T>,
    T: Into<String>,
{
    array_record(API_CONSUMES, string_values(mime_types))
}
