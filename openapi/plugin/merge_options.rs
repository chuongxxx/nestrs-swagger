//! Port map for upstream `lib/plugin/merge-options.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

pub type PluginOptions = Value;

pub fn mergePluginOptions(options: Option<Value>) -> Value {
    let mut merged = json!({
        "dtoFileNameSuffix": [".dto.ts", ".entity.ts"],
        "controllerFileNameSuffix": [".controller.ts"],
        "classValidatorShim": true,
        "classTransformerShim": false,
        "dtoKeyOfComment": "description",
        "controllerKeyOfComment": "summary",
        "introspectComments": false,
        "esmCompatible": false,
        "readonly": false,
        "debug": false,
        "skipDefaultValues": false
    });
    let Some(Value::Object(mut options)) = options else {
        return merged;
    };

    normalize_suffix_array(&mut options, "dtoFileNameSuffix");
    normalize_suffix_array(&mut options, "controllerFileNameSuffix");

    if let Some(target) = merged.as_object_mut() {
        target.extend(options);
    }
    merged
}

fn normalize_suffix_array(options: &mut serde_json::Map<String, Value>, key: &str) {
    if let Some(Value::String(value)) = options.get(key).cloned() {
        options.insert(key.to_string(), json!([value]));
    }
    if let Some(Value::Array(values)) = options.get_mut(key) {
        values.retain(|value| value.as_str() != Some(".ts"));
        if values.is_empty() {
            options.remove(key);
        }
    }
}
