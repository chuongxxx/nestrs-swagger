//! Port map for upstream `lib/utils/resolve-path.util.ts`.
#![allow(non_snake_case, dead_code)]
use std::path::PathBuf;

pub fn resolvePath(path: &str) -> String {
    if path.is_empty() {
        return path.to_string();
    }
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path.to_string_lossy().into_owned()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
            .to_string_lossy()
            .into_owned()
    }
}
