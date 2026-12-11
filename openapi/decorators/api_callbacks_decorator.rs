//! Port map for upstream `lib/decorators/api-callbacks.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::Value;

use super::helpers::createMixedDecorator;
use crate::openapi::constants::decorator_keys::API_CALLBACKS;

pub fn ApiCallbacks(callback_objects: impl IntoIterator<Item = Value>) -> Value {
    createMixedDecorator(
        API_CALLBACKS,
        Value::Array(callback_objects.into_iter().collect()),
    )
}
