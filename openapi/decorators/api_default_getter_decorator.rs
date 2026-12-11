//! Port map for upstream `lib/decorators/api-default-getter.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

use super::helpers::record;
use crate::openapi::constants::decorator_keys::API_DEFAULT_GETTER;

pub fn ApiDefaultGetter(type_name: impl Into<String>, parameter: impl Into<String>) -> Value {
    record(
        API_DEFAULT_GETTER,
        json!({
            "type": type_name.into(),
            "parameter": parameter.into(),
        }),
    )
}
