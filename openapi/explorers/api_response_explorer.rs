//! Port map for upstream `lib/explorers/api-response.explorer.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::constants::decorator_keys::API_RESPONSE;
use serde_json::{Map, Value, json};

fn responses_by_status(responses: &Value) -> Value {
    match responses {
        Value::Array(items) => Value::Object(
            items
                .iter()
                .filter_map(|item| {
                    let status = item.get("status").and_then(Value::as_u64)?;
                    let mut response = item.as_object().cloned().unwrap_or_default();
                    response.remove("status");
                    response.remove("type");
                    Some((status.to_string(), Value::Object(response)))
                })
                .collect(),
        ),
        Value::Object(_) => responses.clone(),
        _ => Value::Object(Map::new()),
    }
}

pub fn exploreApiResponseMetadata(metadata: &Value) -> Option<Value> {
    metadata.get(API_RESPONSE).map(responses_by_status)
}

pub fn exploreGlobalApiResponseMetadata(metadata: &Value) -> Option<Value> {
    metadata
        .get(API_RESPONSE)
        .map(|responses| json!({ "responses": responses_by_status(responses) }))
}
