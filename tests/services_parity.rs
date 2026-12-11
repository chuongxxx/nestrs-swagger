use nest_swagger::openapi::services::{BUILT_IN_TYPES, SwaggerTypesMapper, decoratorsProperties};
use serde_json::json;

#[test]
fn service_constants_and_decorator_properties_are_real_values() {
    assert_eq!(
        BUILT_IN_TYPES(),
        json!(["String", "Boolean", "Number", "Object", "Array"])
    );

    let mappings = decoratorsProperties();
    assert!(mappings.as_array().expect("array").len() >= 20);
    assert!(
        mappings
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["decorator"] == "IsUUID" && entry["property"] == "format")
    );
}

#[test]
fn swagger_types_mapper_maps_parameters_to_openapi_schema() {
    let mapper = SwaggerTypesMapper::new();

    let mapped = mapper.mapParamTypes([json!({
        "name": "limit",
        "in": "query",
        "type": "Number",
        "minimum": 1,
        "maximum": 100
    })]);

    assert_eq!(mapped[0]["name"], "limit");
    assert_eq!(mapped[0]["schema"]["type"], "number");
    assert_eq!(mapped[0]["schema"]["minimum"], 1);
    assert_eq!(mapped[0]["schema"]["maximum"], 100);
    assert!(mapped[0].get("type").is_none());
}

#[test]
fn swagger_types_mapper_preserves_raw_schema_and_array_items() {
    let mapper = SwaggerTypesMapper::new();

    let schema_param = mapper.mapParamTypes([json!({
        "name": "body",
        "schema": { "$ref": "#/components/schemas/User" },
        "required": ["id"]
    })]);
    assert_eq!(
        schema_param[0]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    assert!(schema_param[0].get("type").is_none());

    let array_param = mapper.mapParamTypes([json!({
        "name": "ids",
        "in": "query",
        "type": "String",
        "isArray": true,
        "format": "uuid"
    })]);
    assert_eq!(array_param[0]["schema"]["type"], "array");
    assert_eq!(array_param[0]["schema"]["items"]["type"], "string");
}
