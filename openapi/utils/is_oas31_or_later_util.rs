//! Port map for upstream `lib/utils/is-oas31-or-later.util.ts`.
#![allow(non_snake_case)]

pub fn isOas31OrLater(open_api_version: &str) -> bool {
    let mut segments = open_api_version
        .split('.')
        .map(|part| part.parse::<u64>().unwrap_or(0));
    let major = segments.next().unwrap_or(0);
    let minor = segments.next().unwrap_or(0);

    major > 3 || (major == 3 && minor >= 1)
}
