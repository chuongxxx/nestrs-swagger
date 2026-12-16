//! Project native route syntax to the same OpenAPI template as SwaggerExplorer.
use nest_core::router::legacy_route_converter::LegacyRouteConverter;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[$_\p{ID_Start}]$").unwrap());
static CONTINUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[$\u{200c}\u{200d}\p{ID_Continue}]$").unwrap());
static ANCHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(\^[^)]+\)").unwrap());

fn ident(ch: char, pattern: &Regex) -> bool {
    pattern.is_match(ch.encode_utf8(&mut [0; 4]))
}

pub(crate) fn openapi_path(path: &str) -> Result<(String, Vec<Value>), String> {
    let legacy = LegacyRouteConverter::tryConvert(path, false)
        .replace("::", "\\:")
        .replace("[:]", "\\:");
    let normalized = ANCHOR.replace_all(&legacy, "");
    let mut chars = normalized.chars().peekable();
    let mut depth = 0usize;
    let mut projected = String::new();
    let mut parameters = Vec::new();
    let invalid = || format!("Unsupported Swagger route pattern: {path}");
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let literal = chars.next().ok_or_else(invalid)?;
                if depth <= 1 {
                    projected.push(literal);
                }
            }
            '{' => {
                // Swagger 12.1.3 projects each top-level group one level deep.
                if depth == 1 {
                    projected.push_str("{undefined}");
                }
                depth += 1;
            }
            '}' => depth = depth.checked_sub(1).ok_or_else(invalid)?,
            ':' | '*' => {
                let mut name = String::new();
                if chars.next_if_eq(&'"').is_some() {
                    loop {
                        match chars.next().ok_or_else(invalid)? {
                            '"' => break,
                            '\\' => name.push(chars.next().ok_or_else(invalid)?),
                            ch => name.push(ch),
                        }
                    }
                } else if let Some(first) = chars.next_if(|c| ident(*c, &START)) {
                    name.push(first);
                    while let Some(ch) = chars.next_if(|c| ident(*c, &CONTINUE)) {
                        name.push(ch);
                    }
                }
                if name.is_empty() {
                    return Err(invalid());
                }
                if depth <= 1 {
                    projected.push('{');
                    projected.push_str(&name);
                    projected.push('}');
                    if !parameters
                        .iter()
                        .any(|parameter: &Value| parameter["name"] == name)
                    {
                        parameters.push(json!({
                            "name": name, "in": "path", "required": true, "schema": {"type": "string"}
                        }));
                    }
                }
            }
            '(' | ')' | '[' | ']' | '+' | '?' | '!' => return Err(invalid()),
            literal if depth <= 1 => projected.push(literal),
            _ => {}
        }
    }
    if depth != 0 {
        return Err(invalid());
    }
    if !projected.starts_with('/') {
        projected.insert(0, '/');
    }
    Ok((projected, parameters))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_route_tokens_and_reports_malformed_patterns() {
        for (pattern, expected) in [
            ("/", "/"),
            ("/literal/clock::zone/[:]", "/literal/clock:zone/:"),
            (r"/literal/\!/:id", "/literal/!/{id}"),
            (r#"/files/:"file-name".:ext"#, "/files/{file-name}.{ext}"),
            ("/é/*/tail", "/é/{path2}/tail"),
            ("/files/(.*)", "/files/{path}"),
            ("/files/+", "/files/{path}"),
            ("/files{/:year{/:month}}", "/files/{year}{undefined}"),
        ] {
            assert_eq!(openapi_path(pattern).unwrap().0, expected);
        }
        for path in ["/path/:", "/path/}", "/path/{", "/path/:id?", "/path/\\"] {
            assert!(openapi_path(path).is_err(), "{path}");
        }
    }
}
