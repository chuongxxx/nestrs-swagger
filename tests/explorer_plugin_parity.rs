use nest_swagger::openapi::constants::decorator_keys::*;
use nest_swagger::openapi::explorers::api_consumes_explorer::{
    exploreApiConsumesMetadata, exploreGlobalApiConsumesMetadata,
};
use nest_swagger::openapi::explorers::api_response_explorer::{
    exploreApiResponseMetadata, exploreGlobalApiResponseMetadata,
};
use nest_swagger::openapi::explorers::api_security_explorer::{
    exploreApiSecurityMetadata, exploreGlobalApiSecurityMetadata,
};
use nest_swagger::openapi::plugin::utils::plugin_utils::{
    convertPath, getOutputExtension, getStringLiteralUnionValues, insertAt, isPromiseOrObservable,
    normalizePackagePath, safeDecodeURIComponent,
};
use nest_swagger::openapi::plugin::utils::type_reference_to_identifier_util::typeReferenceToIdentifier;
use nest_swagger::openapi::services::parameter_metadata_accessor::ParameterMetadataAccessor;
use nest_swagger::openapi::swagger_transformer::SwaggerTransformer;
use nest_swagger::openapi::utils::get_global_prefix::getGlobalPrefix;
use nest_swagger::openapi::utils::is_date_ctor_util::isDateCtor;
use serde_json::{Map, json};

#[test]
fn explorers_read_decorator_metadata_shapes() {
    let metadata = json!({
        API_CONSUMES: ["application/xml"],
        API_SECURITY: [{"bearer": []}],
        API_RESPONSE: [{"status": 201, "description": "Created", "type": "User"}]
    });

    assert_eq!(
        exploreApiConsumesMetadata(&metadata),
        Some(json!(["application/xml"]))
    );
    assert_eq!(
        exploreGlobalApiConsumesMetadata(&metadata),
        Some(json!({ "consumes": ["application/xml"] }))
    );
    assert_eq!(
        exploreApiSecurityMetadata(&metadata),
        Some(json!([{ "bearer": [] }]))
    );
    assert_eq!(
        exploreGlobalApiSecurityMetadata(&metadata),
        Some(json!({ "security": [{ "bearer": [] }] }))
    );
    assert_eq!(
        exploreApiResponseMetadata(&metadata),
        Some(json!({ "201": { "description": "Created" } }))
    );
    assert_eq!(
        exploreGlobalApiResponseMetadata(&metadata),
        Some(json!({ "responses": { "201": { "description": "Created" } } }))
    );
}

#[test]
fn transformer_groups_paths_and_webhooks_like_upstream() {
    let transformer = SwaggerTransformer::new();
    let normalized = transformer.normalizePaths(&[
        json!({
            "root": { "path": "/users", "method": "get", "summary": "List" },
            "responses": { "200": { "description": "ok" } }
        }),
        json!({
            "root": { "path": "/hooks/order", "method": "post", "isWebhook": true, "webhookName": "order.created" },
            "responses": { "202": { "description": "accepted" } }
        }),
    ]);

    assert_eq!(normalized["paths"]["/users"]["get"]["summary"], "List");
    assert_eq!(
        normalized["webhooks"]["order.created"]["post"]["responses"]["202"]["description"],
        "accepted"
    );
    assert_eq!(
        normalized["webhookPaths"]["/hooks/order"]["post"]["responses"]["202"]["description"],
        "accepted"
    );
}

#[test]
fn plugin_utils_cover_typescript_compiler_helpers_without_ts_ast() {
    assert_eq!(convertPath(r"C:\app\src\dto.ts"), "C:/app/src/dto.ts");
    assert_eq!(
        safeDecodeURIComponent("src/%E2%9C%93.ts"),
        "src/\u{2713}.ts"
    );
    assert_eq!(getOutputExtension("dto.mts"), ".mjs");
    assert_eq!(insertAt("abcd", 2, "XX"), "abXXcd");
    assert!(isPromiseOrObservable("import(\"rxjs\").Observable<User>"));
    assert!(!isPromiseOrObservable("MyPromise<User>"));
    assert_eq!(
        normalizePackagePath("../node_modules/@scope/pkg/index"),
        "@scope/pkg"
    );
    assert_eq!(
        getStringLiteralUnionValues(&json!({
            "types": [
                { "value": "a" },
                { "value": "b" },
                { "intrinsicName": "null" }
            ]
        })),
        Some(json!({ "values": ["a", "b"], "isNullable": true }))
    );

    let mut imports = Map::new();
    let identifier = typeReferenceToIdentifier(
        &json!({ "typeName": "User", "isArray": true, "arrayDepth": 2 }),
        "src/user.dto.ts",
        &json!({}),
        &mut imports,
    );
    assert_eq!(identifier["identifier"], "[[User]]");
}

#[test]
fn small_utils_and_parameter_accessor_match_upstream_semantics() {
    assert!(isDateCtor(&json!("Date")));
    assert!(!isDateCtor(&json!("String")));
    assert_eq!(
        getGlobalPrefix(&json!({ "config": { "globalPrefix": "api" } })),
        "api"
    );

    let accessor = ParameterMetadataAccessor::new();
    assert_eq!(accessor.mapParamType("3:0"), "body");
    assert_eq!(accessor.mapParamType("4:0"), "query");
    assert_eq!(accessor.mapParamType("5:0"), "path");
    assert_eq!(accessor.mapParamType("6:0"), "header");
    assert_eq!(accessor.mapParamType("0:0"), "placeholder");

    let reflected = accessor.explore(
        &[json!("String")],
        &json!({ "5:0": { "index": 0, "data": "id" } }),
    );
    assert_eq!(
        reflected,
        Some(json!({ "5:0": { "type": "String", "name": "id", "required": true, "in": "path" } }))
    );
}
