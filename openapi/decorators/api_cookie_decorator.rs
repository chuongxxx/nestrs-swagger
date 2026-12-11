//! Explicit metadata builder for upstream `lib/decorators/api-cookie.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

use super::api_security_decorator::ApiSecurity;

pub fn ApiCookieAuth(name: Option<&str>) -> Value {
    ApiSecurity(name.unwrap_or("cookie"), Vec::new())
}
