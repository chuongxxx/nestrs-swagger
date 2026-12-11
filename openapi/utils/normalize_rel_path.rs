//! Port of upstream `lib/utils/normalize-rel-path.ts`.
#![allow(non_snake_case)]

pub fn normalize_rel_path(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut last_was_slash = false;

    for ch in input.chars() {
        if ch == '/' {
            if !last_was_slash {
                output.push(ch);
            }
            last_was_slash = true;
        } else {
            output.push(ch);
            last_was_slash = false;
        }
    }

    output
}

pub fn normalizeRelPath(input: &str) -> String {
    normalize_rel_path(input)
}
