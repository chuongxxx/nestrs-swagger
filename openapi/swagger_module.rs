//! Port map for upstream `lib/swagger-module.ts`.
#![allow(non_snake_case)]

use serde_json::{Value, json};
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlEmitter};

use crate::openapi::document_builder::{GLOBAL_PARAMETERS, GLOBAL_RESPONSES};
use crate::openapi::swagger_scanner::{SwaggerController, SwaggerScanner};
use crate::openapi::utils::{
    isOas31OrLater,
    normalize_document::{convert_nullable_to_oas31, remove_dangling_links},
};

#[derive(Debug, Clone, Default)]
pub struct SwaggerModule;

impl SwaggerModule {
    pub fn new() -> Self {
        Self
    }

    pub fn createDocument(
        config: Value,
        controllers: impl IntoIterator<Item = SwaggerController>,
        options: Option<CreateDocumentOptions>,
    ) -> Value {
        let scanner = SwaggerScanner::new();
        let mut scanned = scanner.scanApplication(controllers);
        crate::native_swagger_scanner::applyGlobalsToScanned(&mut scanned, &config);
        Self::createDocumentFromScanned(config, scanned, options)
    }

    pub fn createDocumentFromScanned(
        mut config: Value,
        mut scanned: Value,
        _options: Option<CreateDocumentOptions>,
    ) -> Value {
        if let Some(config) = config.as_object_mut() {
            config.shift_remove(GLOBAL_PARAMETERS);
            config.shift_remove(GLOBAL_RESPONSES);
        }
        let config_webhooks = config
            .as_object_mut()
            .and_then(|obj| obj.remove("webhooks"));
        let scanned_webhooks = scanned
            .as_object_mut()
            .and_then(|obj| obj.remove("webhooks"));
        let webhook_paths = scanned
            .as_object_mut()
            .and_then(|obj| obj.remove("webhookPaths"));

        let config_components = config
            .get("components")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let scanned_components = scanned
            .get("components")
            .cloned()
            .unwrap_or_else(|| json!({}));

        let mut components = json!({});
        assign_two_levels_deep(&mut components, &config_components);
        assign_two_levels_deep(&mut components, &scanned_components);
        scanned["components"] = components;

        let openapi = config
            .get("openapi")
            .and_then(Value::as_str)
            .unwrap_or("3.0.0")
            .to_owned();

        let mut base = json!({
            "openapi": "3.0.0",
            "paths": {}
        });
        assign_shallow(&mut base, &config);
        assign_shallow(&mut base, &scanned);

        let merged_webhooks = Self::mergeWebhooks(config_webhooks, scanned_webhooks);
        if isOas31OrLater(&openapi) {
            if let Some(webhooks) = merged_webhooks {
                base["webhooks"] = webhooks;
            }
            convert_nullable_to_oas31(&mut base);
        } else if let Some(webhook_paths) = webhook_paths {
            let mut paths = webhook_paths;
            assign_two_levels_deep(&mut paths, &base["paths"]);
            base["paths"] = paths;
        }

        let mut version = openapi
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0));
        let (major, minor) = (version.next().unwrap_or(0), version.next().unwrap_or(0));
        let is_oas32 = major > 3 || (major == 3 && minor >= 2);
        normalize_nonstandard_operations(&mut base["paths"], is_oas32);
        if let Some(webhooks) = base.get_mut("webhooks") {
            normalize_nonstandard_operations(webhooks, is_oas32);
        }
        remove_dangling_links(&mut base);
        base
    }

    pub fn mergeWebhooks(
        config_webhooks: Option<Value>,
        scanned_webhooks: Option<Value>,
    ) -> Option<Value> {
        match (config_webhooks, scanned_webhooks) {
            (None, None) => None,
            (left, right) => {
                let mut merged = json!({});
                if let Some(left) = left {
                    assign_two_levels_deep(&mut merged, &left);
                }
                if let Some(right) = right {
                    assign_two_levels_deep(&mut merged, &right);
                }
                Some(merged)
            }
        }
    }

    pub fn loadPluginMetadata(metadata: Value) -> Value {
        metadata
    }

    pub fn serveDefinitions(document: &Value) -> SwaggerDefinitions {
        let mut yaml = String::new();
        let yaml_doc = json_to_yaml(document);
        let mut emitter = YamlEmitter::new(&mut yaml);
        let _ = emitter.dump(&yaml_doc);

        SwaggerDefinitions {
            json: serde_json::to_string(document).unwrap_or_else(|_| "{}".to_owned()),
            yaml,
        }
    }

    pub fn setup(path: impl Into<String>, document: Value) -> SwaggerSetup {
        let path = validate_path(path.into());
        SwaggerSetup {
            path: path.clone(),
            json_document_url: format!("{path}-json"),
            yaml_document_url: format!("{path}-yaml"),
            document,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CreateDocumentOptions {
    pub include_global_prefix: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwaggerDefinitions {
    pub json: String,
    pub yaml: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwaggerSetup {
    pub path: String,
    pub json_document_url: String,
    pub yaml_document_url: String,
    pub document: Value,
}

fn assign_shallow(dest: &mut Value, source: &Value) {
    if let (Some(dest), Some(source)) = (dest.as_object_mut(), source.as_object()) {
        for (key, value) in source {
            dest.insert(key.clone(), value.clone());
        }
    }
}

fn normalize_nonstandard_operations(items: &mut Value, is_oas32: bool) {
    const EXTRA: &[&str] = &[
        "search",
        "propfind",
        "proppatch",
        "mkcol",
        "copy",
        "move",
        "lock",
        "unlock",
        "query",
    ];
    let Some(items) = items.as_object_mut() else {
        return;
    };
    items.retain(|_, item| {
        let Some(item) = item.as_object_mut() else {
            return true;
        };
        let mut moved = false;
        for &method in EXTRA {
            if (method == "query" && is_oas32) || !item.contains_key(method) {
                continue;
            }
            let operation = item.shift_remove(method).expect("checked method");
            moved = true;
            if is_oas32 {
                let extra = item
                    .entry("additionalOperations")
                    .or_insert_with(|| json!({}));
                if !extra.is_object() {
                    *extra = json!({});
                }
                extra[method.to_ascii_uppercase()] = operation;
            }
        }
        !moved || !item.is_empty()
    });
}

fn assign_two_levels_deep(dest: &mut Value, source: &Value) {
    let (Some(dest), Some(source)) = (dest.as_object_mut(), source.as_object()) else {
        return;
    };

    for (key, value) in source {
        if value.is_object() && dest.get(key).is_some_and(Value::is_object) {
            let nested = dest.get_mut(key).expect("checked object");
            assign_shallow(nested, value);
        } else {
            dest.insert(key.clone(), value.clone());
        }
    }
}

fn validate_path(path: String) -> String {
    let path = path.trim();
    if path.is_empty() || path == "/" {
        return "/".to_owned();
    }
    format!("/{}", path.trim_matches('/'))
}

fn json_to_yaml(value: &Value) -> Yaml {
    match value {
        Value::Null => Yaml::Null,
        Value::Bool(value) => Yaml::Boolean(*value),
        Value::Number(value) => {
            if let Some(int) = value.as_i64() {
                Yaml::Integer(int)
            } else {
                Yaml::Real(value.to_string())
            }
        }
        Value::String(value) => Yaml::String(value.clone()),
        Value::Array(values) => Yaml::Array(values.iter().map(json_to_yaml).collect()),
        Value::Object(values) => {
            let mut hash = Hash::new();
            for (key, value) in values {
                hash.insert(Yaml::String(key.clone()), json_to_yaml(value));
            }
            Yaml::Hash(hash)
        }
    }
}
