use crate::openapi::{SwaggerController, SwaggerRoute};
use nest_common::IntoNativeResponse;
use nest_core::{
    Json, NestApplication,
    router::{
        interfaces::resolved_route_interface::ResolvedRoute,
        router_execution_context::HandlerMetadata,
    },
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

pub struct SwaggerModule;

impl SwaggerModule {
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

    pub fn setup(path: &str, app: &NestApplication, document: Value) -> Result<(), String> {
        let document = Arc::new(document);
        let handler = HandlerMetadata::new(
            "openApiJson",
            Arc::new(move |_, _, _, _| {
                let document = document.clone();
                Box::pin(async move { Json((*document).clone()).into_native_response() })
            }),
        );
        app.registerHttpRoute(ResolvedRoute::new("GET", path, handler)?)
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
fn openapi_path(path: &str) -> Option<(String, Vec<Value>)> {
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
