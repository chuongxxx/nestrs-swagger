//! Port map for upstream `lib/swagger-scanner.ts`.
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::openapi::services::SwaggerTypesMapper;

const API_OPERATION: &str = "swagger/apiOperation";
const API_RESPONSE: &str = "swagger/apiResponse";
const API_PRODUCES: &str = "swagger/apiProduces";
const API_CONSUMES: &str = "swagger/apiConsumes";
const API_TAGS: &str = "swagger/apiUseTags";
const API_PARAMETERS: &str = "swagger/apiParameters";
const API_HEADERS: &str = "swagger/apiHeaders";
const API_SECURITY: &str = "swagger/apiSecurity";
const API_EXCLUDE_ENDPOINT: &str = "swagger/apiExcludeEndpoint";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerRoute {
    pub path: String,
    pub method: String,
    pub operation: Value,
}

impl SwaggerRoute {
    pub fn new(path: impl Into<String>, method: impl Into<String>, operation: Value) -> Self {
        Self {
            path: path.into(),
            method: method.into().to_ascii_lowercase(),
            operation,
        }
    }

    pub fn from_metadata(
        path: impl Into<String>,
        method: impl Into<String>,
        metadata: impl IntoIterator<Item = Value>,
    ) -> Self {
        Self::new(path, method, operation_from_metadata(metadata))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerController {
    pub base_path: String,
    pub tags: Vec<String>,
    pub routes: Vec<SwaggerRoute>,
}

impl SwaggerController {
    pub fn new(base_path: impl Into<String>) -> Self {
        Self {
            base_path: normalize_path(base_path.into()),
            tags: Vec::new(),
            routes: Vec::new(),
        }
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    pub fn with_route(mut self, route: SwaggerRoute) -> Self {
        self.routes.push(route);
        self
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerScanner {
    extra_models: Vec<String>,
}

impl SwaggerScanner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn addExtraModels(&mut self, models: impl IntoIterator<Item = impl Into<String>>) {
        self.extra_models.extend(models.into_iter().map(Into::into));
    }

    pub fn scanApplication(
        &self,
        controllers: impl IntoIterator<Item = SwaggerController>,
    ) -> Value {
        let mut document = json!({
            "paths": {},
            "components": {
                "schemas": {}
            }
        });

        for controller in controllers {
            self.scanModuleControllers(&mut document, controller);
        }

        document
    }

    pub fn scanModuleControllers(&self, document: &mut Value, controller: SwaggerController) {
        for route in controller.routes {
            if route
                .operation
                .get("exclude")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                continue;
            }

            let full_path = join_paths(&controller.base_path, &route.path);
            let mut operation = route.operation;
            if !controller.tags.is_empty() && operation.get("tags").is_none() {
                operation["tags"] = json!(controller.tags);
            }
            if operation.get("responses").is_none() {
                operation["responses"] = json!({
                    "default": { "description": "" }
                });
            }
            document["paths"][full_path][route.method] = operation;
        }
    }

    pub fn getModules(&self) -> Value {
        json!([])
    }

    pub fn getModulePathMetadata(&self, base_path: impl Into<String>) -> Value {
        json!(normalize_path(base_path.into()))
    }

    pub fn initializeSwaggerExplorer(&self) -> Value {
        json!({ "extraModels": self.extra_models })
    }
}

pub fn join_paths(base_path: &str, route_path: &str) -> String {
    let base = normalize_path(base_path);
    let route = normalize_path(route_path);
    match (base.as_str(), route.as_str()) {
        ("/", "/") => "/".to_owned(),
        ("/", route) => route.to_owned(),
        (base, "/") => base.to_owned(),
        (base, route) => format!("{base}{}", route),
    }
}

pub fn operation_from_metadata(metadata: impl IntoIterator<Item = Value>) -> Value {
    let mut operation = json!({
        "responses": {
            "default": { "description": "" }
        }
    });
    let mut parameters: Vec<Value> = Vec::new();
    let mut consumes: Vec<String> = Vec::new();

    for item in metadata {
        let Value::Object(entries) = item else {
            continue;
        };
        for (key, value) in entries {
            match key.as_str() {
                API_OPERATION => merge_object(&mut operation, value),
                API_RESPONSE => merge_object(&mut operation["responses"], value),
                API_TAGS => operation["tags"] = value,
                API_SECURITY => operation["security"] = value,
                API_PRODUCES => operation["produces"] = value,
                API_CONSUMES => {
                    consumes = value
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect();
                    operation["consumes"] = value;
                }
                API_HEADERS | API_PARAMETERS => {
                    if let Some(values) = value.as_array() {
                        for parameter in values {
                            if parameter.get("in").and_then(Value::as_str) == Some("body") {
                                attach_request_body(&mut operation, parameter, &consumes);
                            } else {
                                parameters.push(parameter.clone());
                            }
                        }
                    }
                }
                API_EXCLUDE_ENDPOINT => {
                    operation["exclude"] = value;
                }
                _ => {}
            }
        }
    }

    if !parameters.is_empty() {
        operation["parameters"] = SwaggerTypesMapper::new().mapParamTypes(parameters);
    }

    operation
}

fn attach_request_body(operation: &mut Value, parameter: &Value, consumes: &[String]) {
    let required = parameter
        .get("required")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let description = parameter.get("description").cloned();
    let schema = parameter
        .get("schema")
        .cloned()
        .or_else(|| parameter.get("type").map(schema_from_type))
        .unwrap_or_else(|| json!({}));
    let content_types = if consumes.is_empty() {
        vec!["application/json".to_owned()]
    } else {
        consumes.to_vec()
    };

    let mut request_body = json!({
        "required": required,
        "content": {}
    });
    if let Some(description) = description {
        request_body["description"] = description;
    }
    for content_type in content_types {
        request_body["content"][content_type] = json!({ "schema": schema });
    }
    operation["requestBody"] = request_body;
}

fn schema_from_type(value: &Value) -> Value {
    match value.as_str() {
        Some("String") | Some("string") => json!({ "type": "string" }),
        Some("Number") | Some("number") => json!({ "type": "number" }),
        Some("Boolean") | Some("boolean") => json!({ "type": "boolean" }),
        Some("Array") | Some("array") => json!({ "type": "array", "items": {} }),
        Some(other) => json!({ "$ref": format!("#/components/schemas/{other}") }),
        None => json!({}),
    }
}

fn merge_object(dest: &mut Value, source: Value) {
    let (Some(dest), Some(source)) = (dest.as_object_mut(), source.as_object()) else {
        return;
    };
    for (key, value) in source {
        dest.insert(key.clone(), value.clone());
    }
}

fn normalize_path(path: impl AsRef<str>) -> String {
    let path = path.as_ref().trim();
    if path.is_empty() || path == "/" {
        return "/".to_owned();
    }
    let trimmed = path.trim_matches('/');
    format!("/{trimmed}")
}
