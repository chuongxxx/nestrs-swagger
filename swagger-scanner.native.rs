//! Native application scanner, corresponding to NestJS swagger-scanner / swagger-explorer.
#![allow(non_snake_case)]

use crate::{SwaggerDocumentOptions, native_swagger_module::openapi_path};
use nest_common::{MetadataValue, route_paramtypes::RouteParamtypes};
use nest_core::{
    NestApplication, VersioningType,
    router::{
        interfaces::resolved_route_interface::ResolvedRoute,
        utils::exclude_route_util::isRouteExcluded,
    },
};
use serde_json::{Map, Value, json};
use std::any::TypeId;

/// Bridge existing Swagger metadata builders to the core `#[SetMetadata]` attribute.
pub fn nativeMetadata(value: Value) -> MetadataValue {
    match value {
        Value::Null => MetadataValue::Null,
        Value::Bool(value) => MetadataValue::Bool(value),
        Value::Number(value) => value
            .as_f64()
            .map_or(MetadataValue::Null, MetadataValue::Number),
        Value::String(value) => MetadataValue::String(value),
        Value::Array(values) => {
            MetadataValue::Array(values.into_iter().map(nativeMetadata).collect())
        }
        Value::Object(values) => MetadataValue::Object(
            values
                .into_iter()
                .map(|(k, v)| (k, nativeMetadata(v)))
                .collect(),
        ),
    }
}

fn jsonMetadata(value: MetadataValue) -> Value {
    match value {
        MetadataValue::Null => Value::Null,
        MetadataValue::Bool(value) => json!(value),
        MetadataValue::Number(value) => json!(value),
        MetadataValue::String(value) => json!(value),
        MetadataValue::Array(values) => {
            Value::Array(values.into_iter().map(jsonMetadata).collect())
        }
        MetadataValue::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(k, v)| (k, jsonMetadata(v)))
                .collect(),
        ),
    }
}

fn isExcluded(value: Option<MetadataValue>) -> bool {
    let Some(value) = value.map(jsonMetadata) else {
        return false;
    };
    value
        .as_bool()
        .or_else(|| value["disable"].as_bool())
        .or_else(|| value.get(0).and_then(Value::as_bool))
        .unwrap_or(false)
}

fn primitiveSchema(ty: Option<TypeId>) -> Option<Value> {
    let ty = ty?;
    let kind = if [TypeId::of::<String>(), TypeId::of::<&'static str>()].contains(&ty) {
        "string"
    } else if ty == TypeId::of::<bool>() {
        "boolean"
    } else if [
        TypeId::of::<u8>(),
        TypeId::of::<u16>(),
        TypeId::of::<u32>(),
        TypeId::of::<u64>(),
        TypeId::of::<usize>(),
        TypeId::of::<i8>(),
        TypeId::of::<i16>(),
        TypeId::of::<i32>(),
        TypeId::of::<i64>(),
        TypeId::of::<isize>(),
        TypeId::of::<f32>(),
        TypeId::of::<f64>(),
    ]
    .contains(&ty)
    {
        // TypeScript reflects all of these as Number, not integer.
        "number"
    } else {
        return None;
    };
    Some(json!({"type": kind}))
}

fn reflectedFields(
    route: &ResolvedRoute,
    options: &SwaggerDocumentOptions,
    inferred_paths: Vec<Value>,
) -> (Vec<Value>, Option<Value>) {
    let mut parameters = Vec::new();
    let mut body = None;
    let mut declared: Vec<_> = route.handler.params.iter().collect();
    declared.sort_by_key(|parameter| std::cmp::Reverse(parameter.index));
    for parameter in declared {
        let schema = parameter
            .schema
            .as_ref()
            .and_then(|s| s.downcast_ref::<Value>())
            .cloned()
            .or_else(|| primitiveSchema(parameter.metatype))
            .or_else(|| {
                parameter
                    .metatype
                    .and_then(|ty| options.models.get(&ty))
                    .map(|name| json!({"$ref": format!("#/components/schemas/{name}")}))
            });
        let Some(schema) = schema else {
            continue;
        };
        let location = match parameter.kind {
            RouteParamtypes::Param => "path",
            RouteParamtypes::Query => "query",
            RouteParamtypes::Headers => "header",
            RouteParamtypes::Body if parameter.data.is_none() => {
                body =
                    Some(json!({"required":true,"content":{"application/json":{"schema":schema}}}));
                continue;
            }
            _ => continue,
        };
        if let Some(name) = &parameter.data {
            parameters.push(json!({"name":name,"in":location,"required":true,"schema":schema}));
        }
    }
    // NestJS reflects declared parameters, rather than inventing a type or
    // parameter entry for every placeholder in the handler's route pattern.
    parameters
        .retain(|p| p["in"] != "path" || inferred_paths.iter().any(|i| i["name"] == p["name"]));
    (parameters, body)
}

fn controllerName(qualified: &str) -> &str {
    qualified
        .split('<')
        .next()
        .unwrap_or(qualified)
        .rsplit("::")
        .next()
        .unwrap_or(qualified)
}

pub(crate) fn scanApplication(
    app: &NestApplication,
    options: &SwaggerDocumentOptions,
) -> Result<Value, String> {
    use crate::openapi::decorators::helpers::{
        API_EXCLUDE_CONTROLLER, API_EXCLUDE_ENDPOINT, API_OPERATION, API_RESPONSE, API_TAGS,
    };
    let cfg = app.getConfig();
    let prefix = cfg.getGlobalPrefix();
    let prefix = format!("/{}", prefix.trim_matches('/'));
    let exclusions = cfg.getGlobalPrefixOptions().exclude;
    let versioning = cfg.getVersioningOptions();
    let mut paths = json!({});
    for route in app.getRoutes().iter() {
        let Some(controller) = route
            .instanceWrapper
            .as_ref()
            .map(|w| controllerName(&w.name))
        else {
            continue;
        };
        if isExcluded(route.controllerMetadata(API_EXCLUDE_CONTROLLER))
            || isExcluded(route.methodMetadata(API_EXCLUDE_ENDPOINT))
            || !matches!(
                route.method.as_str(),
                "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS" | "HEAD" | "TRACE"
            )
        {
            continue;
        }
        let mut resolved = route.path.as_str();
        if options.ignoreGlobalPrefix
            && prefix != "/"
            && !isRouteExcluded(
                &exclusions,
                route.rawPath.as_deref().unwrap_or(resolved),
                &route.method,
            )
        {
            if let Some(rest) = resolved
                .strip_prefix(&prefix)
                .filter(|p| p.is_empty() || p.starts_with('/'))
            {
                resolved = if rest.is_empty() { "/" } else { rest };
            }
        }
        let Some((path, inferred_paths)) = openapi_path(resolved) else {
            continue;
        };
        let version = versioning.as_ref().and_then(|v| {
            let value = route.version.as_ref()?.first()?.as_deref()?;
            Some(match &v.strategy {
                VersioningType::Uri => format!("v{value}"),
                VersioningType::UriPrefix(prefix) => {
                    format!("{}{value}", prefix.as_deref().unwrap_or(""))
                }
                _ => value.to_owned(),
            })
        });
        let id = options.operationIdFactory.as_ref().map_or_else(
            || {
                version.as_ref().map_or_else(
                    || format!("{controller}_{}", route.methodName),
                    |v| format!("{controller}_{}_{v}", route.methodName),
                )
            },
            |factory| factory(controller, &route.methodName, version.as_deref()),
        );
        let status = route
            .handler
            .status
            .unwrap_or(if route.method == "POST" { 201 } else { 200 })
            .to_string();
        let mut responses = Map::new();
        for metadata in [
            route.controllerMetadata(API_RESPONSE),
            route.methodMetadata(API_RESPONSE),
        ]
        .into_iter()
        .flatten()
        {
            if let Value::Object(entries) = jsonMetadata(metadata) {
                responses.extend(entries);
            }
        }
        if responses.is_empty() {
            responses.insert(status, json!({"description":""}));
        }

        let (parameters, body) = reflectedFields(route, options, inferred_paths);
        let mut operation = json!({"operationId":id,"parameters":parameters,"responses":responses});
        if let Some(body) = body {
            operation["requestBody"] = body;
        }
        let tags = route.controllerMetadata(API_TAGS).map(jsonMetadata);
        let mut tags = tags.and_then(|t| t.as_array().cloned()).unwrap_or_default();
        if tags.is_empty() && options.autoTagControllers {
            tags.push(json!(
                controller.strip_suffix("Controller").unwrap_or(controller)
            ));
        }
        if let Some(Value::Array(method_tags)) = route.methodMetadata(API_TAGS).map(jsonMetadata) {
            for tag in method_tags {
                if !tags.contains(&tag) {
                    tags.push(tag);
                }
            }
        }
        if !tags.is_empty() {
            operation["tags"] = json!(tags);
        }
        if let Some(Value::Object(metadata)) = route.methodMetadata(API_OPERATION).map(jsonMetadata)
        {
            operation
                .as_object_mut()
                .expect("operation is an object")
                .extend(metadata);
        }
        let method = route.method.to_ascii_lowercase();
        if paths[&path].get(&method).is_some() {
            return Err(format!(
                "Multiple registered routes map to one OpenAPI operation: {} {path}",
                route.method
            ));
        }
        paths[path][method] = operation;
    }
    Ok(json!({"paths":paths,"components":{"schemas":options.schemas}}))
}
