//! Explicit metadata builder for upstream `lib/decorators/api-hide-property.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::record;

pub fn ApiHideProperty() -> Value {
    record("swagger/apiHideProperty", json!(true))
}
