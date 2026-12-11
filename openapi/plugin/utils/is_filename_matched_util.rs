//! Port map for upstream `lib/plugin/utils/is-filename-matched.util.ts`.
#![allow(non_snake_case, dead_code)]

pub fn isFilenameMatched(patterns: &[impl AsRef<str>], filename: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| filename.contains(pattern.as_ref()))
}
