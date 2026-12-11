//! Port map for upstream `lib/decorators/api-webhook.decorator.ts`.
#![allow(non_snake_case, dead_code)]
use serde_json::{Value, json};

use super::helpers::createMethodDecorator;
use crate::openapi::constants::decorator_keys::API_WEBHOOK;

pub fn ApiWebhook(name: Option<&str>) -> Value {
    createMethodDecorator(API_WEBHOOK, name.map_or(json!(true), |name| json!(name)))
}
