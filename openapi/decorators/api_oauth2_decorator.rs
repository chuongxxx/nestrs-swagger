//! Explicit metadata builder for upstream `lib/decorators/api-oauth2.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::api_security_decorator::ApiSecurity;

pub fn ApiOAuth2(scopes: Vec<String>, name: Option<&str>) -> Value {
    ApiSecurity(name.unwrap_or("oauth2"), scopes)
}
