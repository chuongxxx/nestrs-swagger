//! Port of upstream `lib/utils/validate-global-prefix.util.ts`.
#![allow(non_snake_case)]

pub fn validate_global_prefix(global_prefix: &str) -> bool {
    !global_prefix.is_empty() && global_prefix != "/"
}

pub fn validateGlobalPrefix(global_prefix: &str) -> bool {
    validate_global_prefix(global_prefix)
}
