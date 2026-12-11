use nest_swagger::openapi::{
    DeepPartialType, IntersectionType, OmitType, PartialType, PickType, clonePluginMetadataFactory,
};
use serde_json::json;

fn user_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["id", "email", "profile"],
        "properties": {
            "id": { "type": "string", "format": "uuid" },
            "email": { "type": "string", "format": "email" },
            "profile": {
                "type": "object",
                "required": ["displayName"],
                "properties": {
                    "displayName": { "type": "string" }
                }
            }
        }
    })
}

#[test]
fn partial_type_removes_required_without_dropping_properties() {
    let partial = PartialType(&user_schema());

    assert!(partial.get("required").is_none());
    assert_eq!(partial["properties"]["id"]["format"], "uuid");
}

#[test]
fn pick_and_omit_type_filter_properties_and_required() {
    let picked = PickType(&user_schema(), ["id", "email"]);
    assert!(picked["properties"].get("profile").is_none());
    assert_eq!(picked["required"], json!(["id", "email"]));

    let omitted = OmitType(&user_schema(), ["email"]);
    assert!(omitted["properties"].get("email").is_none());
    assert_eq!(omitted["required"], json!(["id", "profile"]));
}

#[test]
fn intersection_type_merges_properties_and_required() {
    let merged = IntersectionType([
        json!({ "properties": { "id": { "type": "string" } }, "required": ["id"] }),
        json!({ "properties": { "name": { "type": "string" } }, "required": ["name"] }),
    ]);

    assert_eq!(merged["properties"]["id"]["type"], "string");
    assert_eq!(merged["properties"]["name"]["type"], "string");
    assert_eq!(merged["required"], json!(["id", "name"]));
}

#[test]
fn deep_partial_type_removes_nested_required() {
    let partial = DeepPartialType(&user_schema());

    assert!(partial.get("required").is_none());
    assert!(partial["properties"]["profile"].get("required").is_none());
}

#[test]
fn clone_plugin_metadata_factory_clones_value() {
    let metadata = json!({ "field": { "required": true } });

    assert_eq!(clonePluginMetadataFactory(&metadata), metadata);
}
