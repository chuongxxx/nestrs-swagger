use crate::openapi::swagger_ui::{serialize_document_json, serialize_document_yaml};
use crate::openapi::{SwaggerController, SwaggerRoute};
use nest_common::{HttpError, HttpValue};
use nest_core::{NestApplication, router::interfaces::resolved_route_interface::ResolvedRoute};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

use crate::{SwaggerDocumentOptions, native_swagger_scanner::scanApplication};

pub struct SwaggerModule;

impl SwaggerModule {
    /// Scan native Nest controllers, using NestJS operation defaults.
    ///
    /// Pass `None` for default options, or use `SwaggerDocumentOptions`
    /// to register Rust model types and customize the scan.
    #[allow(non_snake_case)]
    pub async fn createDocument(
        app: &NestApplication,
        config: Value,
        options: Option<SwaggerDocumentOptions>,
    ) -> Result<Value, String> {
        app.init().await?;
        let scanned = scanApplication(app, &options.unwrap_or_default())?;
        Ok(crate::openapi::SwaggerModule::createDocumentFromScanned(
            config, scanned, None,
        ))
    }

    /// Call after setting the prefix, versioning and other routing options.
    /// Optional operation metadata is indexed by (HTTP method, resolved path).
    pub async fn create_document(
        app: &NestApplication,
        config: Value,
        metadata: &BTreeMap<(String, String), Value>,
    ) -> Result<Value, String> {
        app.init().await?;
        let mut controller = SwaggerController::new("/");
        for route in app.getRoutes().iter() {
            if let Some(operation) = document_route(route, metadata)? {
                controller = controller.with_route(operation);
            }
        }
        Ok(crate::openapi::SwaggerModule::createDocument(
            config,
            [controller],
            None,
        ))
    }

    /// Mount Swagger UI (when enabled) and raw OpenAPI JSON and YAML.
    /// Register middleware that protects these endpoints before calling setup.
    pub fn setup(path: &str, app: &NestApplication, document: Value) -> Result<(), String> {
        let mount = format!("/{}", path.trim_matches('/'));
        if !mount.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~')
        }) || mount
            .split('/')
            .any(|segment| matches!(segment, "." | ".."))
            || mount.contains("//")
        {
            return Err("Swagger mount must be a literal URL path".into());
        }

        let json_path = format!("{mount}-json");
        let yaml_path = format!("{mount}-yaml");
        let json = serialize_document_json(&document).into_bytes();
        let yaml = serialize_document_yaml(&document)
            .map_err(|error| error.to_string())?
            .into_bytes();
        #[cfg(feature = "swagger-ui")]
        let ui = SwaggerUi::new(&mount, &document)?;
        let adapter = app.getHttpAdapter();
        app.useMiddleware(vec![Arc::new(move |request, response, next| {
            if !matches!(request.method.as_str(), "GET" | "HEAD") {
                return next();
            }
            let path = request.path.split('?').next().unwrap_or_default();
            let representation = match path {
                path if path == json_path => {
                    Some(("application/json; charset=utf-8", json.as_slice()))
                }
                path if path == yaml_path => Some(("text/yaml; charset=utf-8", yaml.as_slice())),
                #[cfg(feature = "swagger-ui")]
                path => ui.get(path),
                #[cfg(not(feature = "swagger-ui"))]
                _ => None,
            };
            let Some((content_type, bytes)) = representation else {
                return next();
            };
            let adapter = adapter.clone();
            let length = bytes.len();
            let body = (request.method != "HEAD")
                .then(|| Arc::new(HttpValue::Bytes(bytes.to_vec())) as nest_common::Instance);
            Box::pin(async move {
                adapter
                    .setHeader(&response, "content-type", content_type)
                    .map_err(HttpError::Unknown)?;
                adapter
                    .setHeader(&response, "content-length", &length.to_string())
                    .map_err(HttpError::Unknown)?;
                adapter
                    .reply(&response, body, Some(200))
                    .map_err(HttpError::Unknown)
            })
        })])
    }
}

#[cfg(feature = "swagger-ui")]
struct SwaggerUi {
    mount: String,
    directory: String,
    index: Vec<u8>,
    index_with_slash: Vec<u8>,
    assets: BTreeMap<&'static str, Vec<u8>>,
}

#[cfg(feature = "swagger-ui")]
impl SwaggerUi {
    fn new(mount: &str, document: &Value) -> Result<Self, String> {
        use crate::openapi::swagger_ui::{buildSwaggerHTMLDefault, buildSwaggerInitJSDefault};
        let directory = format!("{}/", mount.trim_end_matches('/'));
        let relative = format!("{}/", mount.rsplit('/').next().unwrap_or_default());
        let mut assets = BTreeMap::new();
        let config = Arc::new(utoipa_swagger_ui::Config::default());
        for name in [
            "swagger-ui.css",
            "swagger-ui-bundle.js",
            "swagger-ui-standalone-preset.js",
            "favicon-16x16.png",
            "favicon-32x32.png",
            "oauth2-redirect.html",
        ] {
            let file = utoipa_swagger_ui::serve(name, config.clone())
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("Swagger UI asset missing: {name}"))?;
            assets.insert(name, file.bytes.into_owned());
        }
        assets.insert(
            "swagger-ui-init.js",
            buildSwaggerInitJSDefault(document).into_bytes(),
        );
        Ok(Self {
            mount: mount.into(),
            directory,
            index: buildSwaggerHTMLDefault(&relative).into_bytes(),
            index_with_slash: buildSwaggerHTMLDefault("./").into_bytes(),
            assets,
        })
    }

    fn get(&self, path: &str) -> Option<(&'static str, &[u8])> {
        const HTML: &str = "text/html; charset=utf-8";
        if path == self.directory {
            return Some((HTML, &self.index_with_slash));
        }
        if path == self.mount {
            return Some((HTML, &self.index));
        }
        let name = path.strip_prefix(&self.directory)?;
        let bytes = self.assets.get(name)?;
        Some((
            match name {
                "swagger-ui.css" => "text/css",
                "favicon-16x16.png" | "favicon-32x32.png" => "image/png",
                "oauth2-redirect.html" => HTML,
                _ => "text/javascript; charset=utf-8",
            },
            bytes,
        ))
    }
}
fn document_route(
    route: &ResolvedRoute,
    metadata: &BTreeMap<(String, String), Value>,
) -> Result<Option<SwaggerRoute>, String> {
    if !matches!(
        route.method.as_str(),
        "GET" | "PUT" | "POST" | "DELETE" | "OPTIONS" | "HEAD" | "PATCH" | "TRACE"
    ) {
        return Ok(None);
    }
    let Some((path, mut params)) = openapi_path(&route.path) else {
        return Ok(None);
    };
    let mut operation = metadata
        .get(&(route.method.clone(), route.path.clone()))
        .cloned()
        .unwrap_or_else(|| json!({}));
    let operation = operation.as_object_mut().ok_or_else(|| {
        format!(
            "OpenAPI metadata for {} {} must be an object",
            route.method, route.path
        )
    })?;
    let default_status = if route.method == "POST" { 201 } else { 200 };
    let status = route.handler.status.unwrap_or(default_status).to_string();
    operation.entry("responses").or_insert_with(|| {
        json!({
            status: {"description": "Success"}
        })
    });
    if !params.is_empty() {
        let declared = operation
            .entry("parameters")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| {
                format!(
                    "OpenAPI parameters for {} {} must be an array",
                    route.method, route.path
                )
            })?;
        params.retain(|param| {
            !declared
                .iter()
                .any(|other| other["in"] == "path" && other["name"] == param["name"])
        });
        declared.extend(params);
    }
    Ok(Some(SwaggerRoute::new(
        path,
        &route.method,
        json!(operation),
    )))
}

// A wildcard or optional segment carries semantics an OpenAPI path does not
// describe. Explicit documentation can model separate concrete paths.
pub(crate) fn openapi_path(path: &str) -> Option<(String, Vec<Value>)> {
    let mut parameters = Vec::new();
    let segments = path
        .split('/')
        .map(|segment| {
            if let Some(name) = segment.strip_prefix(':') {
                if name.is_empty() || !name.chars().all(|c| c == '_' || c.is_alphanumeric()) {
                    return None;
                }
                parameters.push(json!({
                    "name": name, "in": "path", "required": true, "schema": {"type": "string"}
                }));
                Some(format!("{{{name}}}"))
            } else if segment.contains(['*', '{', '}', ':', '?', '\\', '(', ')', '[', ']']) {
                None
            } else {
                Some(segment.into())
            }
        })
        .collect::<Option<Vec<_>>>()?;
    Some((segments.join("/"), parameters))
}
