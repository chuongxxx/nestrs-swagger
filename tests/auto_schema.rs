#![allow(dead_code)]

extern crate nest_swagger as swagger;

use nest_swagger::openapi::services::SchemaObjectFactory;
use nest_swagger::openapi::{
    ApiBody, ApiOkResponse, ApiSchema, DocumentBuilder, SwaggerController, SwaggerModule,
    SwaggerRoute, generateSchema, generateSchemaWithExtra, getSchemaPath, refs_for, schema_ref,
};
use serde_json::json;

#[derive(ApiSchema)]
struct UserEntity {
    #[schema(format = "uuid")]
    id: String,
}

#[nest_swagger::openapi::api_dto]
#[derive(Debug)]
struct CreateUserDto {
    #[api_property(format = "email", example = "user@example.com")]
    email: String,
    #[api_property_optional]
    nickname: Option<String>,
}

#[derive(ApiSchema)]
struct ProfileDto {
    display_name: String,
}

#[derive(ApiSchema)]
struct UserWithProfileDto {
    profile: ProfileDto,
    tags: Vec<String>,
    nickname: Option<String>,
}

#[derive(ApiSchema)]
enum UserKind {
    Admin,
    Member,
}

#[test]
fn generate_schema_uses_utoipa_derive_instead_of_manual_schema_impl() {
    let generated = generateSchema::<UserEntity>();

    assert_eq!(
        generated["schemas"]["UserEntity"]["properties"]["id"]["type"],
        "string"
    );
    assert_eq!(
        generated["schemas"]["UserEntity"]["properties"]["id"]["format"],
        "uuid"
    );
    assert_eq!(generated["schema"], generated["schemas"]["UserEntity"]);
}

#[test]
fn api_dto_attribute_maps_api_property_to_schema_metadata() {
    let generated = generateSchema::<CreateUserDto>();

    assert_eq!(
        generated["schemas"]["CreateUserDto"]["properties"]["email"]["format"],
        "email"
    );
    assert!(
        !generated["schemas"]["CreateUserDto"]["required"]
            .as_array()
            .is_some_and(|required| required.iter().any(|field| field == "nickname"))
    );
}

#[test]
fn schema_object_factory_explores_to_schema_models() {
    let mut factory = SchemaObjectFactory::new();
    let mut schemas = serde_json::Map::new();

    let name = factory.exploreModelSchema::<UserEntity>(&mut schemas);

    assert_eq!(name, "UserEntity");
    assert_eq!(schemas["UserEntity"]["properties"]["id"]["format"], "uuid");
}

#[test]
fn generate_schema_collects_nested_optional_array_and_enum_schemas() {
    let generated = generateSchema::<UserWithProfileDto>();

    assert!(generated["schemas"].get("UserWithProfileDto").is_some());
    assert!(generated["schemas"].get("ProfileDto").is_some());
    assert_eq!(
        generated["schemas"]["UserWithProfileDto"]["properties"]["profile"]["$ref"],
        "#/components/schemas/ProfileDto"
    );
    assert_eq!(
        generated["schemas"]["UserWithProfileDto"]["properties"]["tags"]["type"],
        "array"
    );
    assert!(
        generated["schemas"]["UserWithProfileDto"]["properties"]
            .get("nickname")
            .is_some()
    );

    let enum_generated = generateSchema::<UserKind>();
    assert_eq!(enum_generated["schemas"]["UserKind"]["type"], "string");
    assert_eq!(
        enum_generated["schemas"]["UserKind"]["enum"],
        json!(["Admin", "Member"])
    );
}

#[test]
fn generate_schema_merges_extra_schemas() {
    let mut extra = serde_json::Map::new();
    extra.insert(
        "ExternalDto".to_string(),
        json!({ "type": "object", "properties": { "ok": { "type": "boolean" } } }),
    );

    let generated = generateSchemaWithExtra::<UserEntity>(extra);

    assert_eq!(generated["schemas"]["ExternalDto"]["type"], "object");
    assert_eq!(
        generated["schemas"]["UserEntity"]["properties"]["id"]["format"],
        "uuid"
    );
}

#[test]
fn schema_path_helpers_emit_component_refs() {
    assert_eq!(
        getSchemaPath("UserEntity"),
        "#/components/schemas/UserEntity"
    );
    assert_eq!(
        refs_for::<UserEntity>(),
        json!([{ "$ref": "#/components/schemas/UserEntity" }])
    );
    assert_eq!(
        schema_ref::<UserEntity>(),
        json!({ "$ref": "#/components/schemas/UserEntity" })
    );
}

#[test]
fn document_builder_registers_to_schema_components_for_routes() {
    let config = DocumentBuilder::new().addSchema::<UserEntity>().build();
    let route = SwaggerRoute::from_metadata(
        "/users",
        "post",
        [
            ApiBody(json!({
                "schema": schema_ref::<UserEntity>()
            })),
            ApiOkResponse(json!({ "description": "ok" })),
        ],
    );

    let document = SwaggerModule::createDocument(
        config,
        [SwaggerController::new("/v1").with_route(route)],
        None,
    );

    assert_eq!(
        document["paths"]["/v1/users"]["post"]["requestBody"]["content"]["application/json"]["schema"]
            ["$ref"],
        "#/components/schemas/UserEntity"
    );
    assert_eq!(
        document["components"]["schemas"]["UserEntity"]["properties"]["id"]["format"],
        "uuid"
    );
}
