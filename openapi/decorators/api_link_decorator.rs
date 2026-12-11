//! Port map for upstream `lib/decorators/api-link.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

use super::helpers::record;
use crate::openapi::constants::decorator_keys::API_LINK;

pub type ApiLinkOptions = Value;

pub fn ApiLink(options: ApiLinkOptions) -> Value {
    let from_field = options
        .get("fromField")
        .cloned()
        .unwrap_or_else(|| json!("id"));
    record(
        API_LINK,
        json!({
            "from": options.get("from").cloned().unwrap_or(Value::Null),
            "field": from_field,
            "parameter": options.get("routeParam").cloned().unwrap_or(Value::Null),
        }),
    )
}
