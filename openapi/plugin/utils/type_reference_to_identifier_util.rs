//! Port map for upstream `lib/plugin/utils/type-reference-to-identifier.util.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::plugin_utils::replaceImportPath;

pub fn typeReferenceToIdentifier(
    type_reference_descriptor: &Value,
    host_filename: &str,
    options: &Value,
    type_imports: &mut serde_json::Map<String, Value>,
) -> Value {
    let type_name = type_reference_descriptor
        .get("typeName")
        .and_then(Value::as_str)
        .unwrap_or("Object");
    let replaced = replaceImportPath(type_name, host_filename, options);
    let import_path = replaced.get("importPath").and_then(Value::as_str);
    let mut reference = replaced
        .get("typeReference")
        .and_then(Value::as_str)
        .unwrap_or(type_name)
        .to_string();

    if options
        .get("readonly")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        && reference.contains("import")
    {
        if let Some(path) = import_path {
            type_imports
                .entry(path.to_string())
                .or_insert_with(|| Value::String(reference.clone()));
            reference = format!("t[\"{}\"].{}", path, type_name);
        }
    }

    if type_reference_descriptor
        .get("isArray")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        let depth = type_reference_descriptor
            .get("arrayDepth")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        for _ in 0..depth {
            reference = format!("[{}]", reference);
        }
    }

    json!({ "identifier": reference })
}
