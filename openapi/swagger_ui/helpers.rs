//! Helpers ported from upstream `lib/swagger-ui/helpers.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::Value;

/// Transforms Swagger UI init options into JavaScript inserted into the init file.
pub fn buildJSInitOptions(init_options: &Value) -> String {
    let json = serde_json::to_string_pretty(init_options)
        .expect("serde_json::Value should always serialize");
    format!("let options = {json};")
}
