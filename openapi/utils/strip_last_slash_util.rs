//! Port of upstream `lib/utils/strip-last-slash.util.ts`.
#![allow(non_snake_case)]

pub fn strip_last_slash(path: &str) -> String {
    path.strip_suffix('/').unwrap_or(path).to_owned()
}

pub fn stripLastSlash(path: &str) -> String {
    strip_last_slash(path)
}
