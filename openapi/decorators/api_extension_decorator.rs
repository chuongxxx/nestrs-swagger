//! Port map for upstream `lib/decorators/api-extension.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

use super::helpers::record;
use crate::openapi::constants::decorator_keys::API_EXTENSION;

pub fn ApiExtension(extension_key: impl Into<String>, extension_properties: Value) -> Value {
    let extension_key = extension_key.into();
    if !extension_key.starts_with("x-") {
        return json!({
            "error": "Extension key is not prefixed. Please ensure you prefix it with `x-`."
        });
    }
    record(
        API_EXTENSION,
        json!({ extension_key: extension_properties }),
    )
}
