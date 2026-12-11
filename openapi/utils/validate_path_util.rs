//! Port of upstream `lib/utils/validate-path.util.ts`.
#![allow(non_snake_case)]

pub fn validate_path(input_path: &str) -> String {
    if input_path.starts_with('/') {
        input_path.to_owned()
    } else {
        format!("/{input_path}")
    }
}

pub fn validatePath(input_path: &str) -> String {
    validate_path(input_path)
}
