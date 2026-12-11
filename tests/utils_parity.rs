use nest_swagger::openapi::*;
use serde_json::{Value, json};

fn object_keys(value: &Value) -> Vec<String> {
    value
        .as_object()
        .expect("expected object")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn path_helpers_match_upstream_behavior() {
    assert_eq!(normalizeRelPath("////test///1"), "/test/1");
    assert_eq!(validatePath("pets"), "/pets");
    assert_eq!(validatePath("/pets"), "/pets");
    assert!(validateGlobalPrefix("api"));
    assert!(validateGlobalPrefix("/api"));
    assert!(!validateGlobalPrefix(""));
    assert!(!validateGlobalPrefix("/"));
    assert_eq!(stripLastSlash("/api/"), "/api");
    assert_eq!(stripLastSlash("/api"), "/api");
}

#[test]
fn assign_two_levels_deep_merges_one_nested_level() {
    let mut dest = json!({
        "foo": {
            "bar": 1,
            "baz": 2,
            "bag": { "x": 1 }
        }
    });

    let result = assignTwoLevelsDeep(
        &mut dest,
        &[json!({
            "foo": {
                "baz": 3,
                "bag": { "y": 2 }
            }
        })],
    );

    assert_eq!(
        result,
        json!({
            "foo": {
                "bar": 1,
                "baz": 3,
                "bag": { "y": 2 }
            }
        })
    );
    assert_eq!(dest, result);
}

#[test]
fn merge_and_uniq_merges_arrays_by_index_then_deduplicates() {
    assert_eq!(
        mergeAndUniq(
            &json!(["application/json", "text/plain"]),
            &json!(["application/json"])
        ),
        json!(["application/json", "text/plain"])
    );
    assert_eq!(
        mergeAndUniq(&json!(["class"]), &json!(["method"])),
        json!(["method"])
    );
}

#[test]
fn removes_null_sentinel_for_undefined_keys() {
    let mut value = json!({
        "kept": true,
        "removed": null,
        "nested": { "left_alone": null }
    });

    removeUndefinedKeys(&mut value);

    assert_eq!(
        value,
        json!({
            "kept": true,
            "nested": { "left_alone": null }
        })
    );
}

#[test]
fn object_key_helpers_preserve_requested_order() {
    let value = json!({
        "z": 1,
        "a": 2,
        "m": 3
    });

    assert_eq!(
        object_keys(&sortObjectLexicographically(&value)),
        vec!["a".to_owned(), "m".to_owned(), "z".to_owned()]
    );
    assert_eq!(
        object_keys(&reverseObjectKeys(&value)),
        vec!["m".to_owned(), "a".to_owned(), "z".to_owned()]
    );
}

#[test]
fn apply_example_max_depth_trims_examples_and_strips_metadata() {
    let mut schemas = json!({
        "Pet": {
            "example": {
                "name": "Ada",
                "owner": {
                    "name": "Grace",
                    "address": {
                        "city": "London"
                    }
                }
            },
            "properties": {
                "tag": {
                    "exampleMaxDepth": 1,
                    "example": {
                        "label": {
                            "text": "friend"
                        }
                    }
                }
            },
            "allOf": [
                {
                    "examples": [
                        {
                            "a": {
                                "b": 1
                            }
                        }
                    ]
                }
            ]
        }
    });

    applyExampleMaxDepth(&mut schemas, Some(2));

    assert_eq!(
        schemas,
        json!({
            "Pet": {
                "example": {
                    "name": "Ada",
                    "owner": {
                        "name": "Grace",
                        "address": {}
                    }
                },
                "properties": {
                    "tag": {
                        "example": {
                            "label": {}
                        }
                    }
                },
                "allOf": [
                    {
                        "examples": [
                            {
                                "a": {
                                    "b": 1
                                }
                            }
                        ]
                    }
                ]
            }
        })
    );
}

#[test]
fn enum_utils_match_upstream_object_and_array_behavior() {
    let numeric_enum = json!({
        "1": "SMALL",
        "2": "BIG",
        "SMALL": 1,
        "BIG": 2
    });
    assert_eq!(getEnumValues(&numeric_enum), json!([1, 2]));
    assert_eq!(getEnumType(&json!(["a", "b"])), "string");
    assert_eq!(getEnumType(&json!([true, false])), "boolean");
    assert_eq!(getEnumType(&json!([1, 2])), "number");

    let mut param = json!({ "isArray": true });
    addEnumArraySchema(
        &mut param,
        &json!({ "enum": ["A", "B"], "enumName": "Letter" }),
    );

    assert_eq!(param["schema"]["type"], "array");
    assert_eq!(param["schema"]["items"]["enum"], json!(["A", "B"]));
    assert_eq!(param["enumName"], "Letter");
    assert!(param.get("isArray").is_none());

    assert!(isEnumArray(&json!({ "isArray": true, "enum": ["A"] })));
    assert!(isEnumDefined(&json!({ "enum": ["A"] })));
    assert!(isEnumMetadata(
        &json!({ "isArray": true, "items": { "enum": ["A"] } })
    ));
}

#[test]
fn strip_dynamic_defaults_walks_nested_schema_nodes() {
    let mut schemas = json!({
        "Pet": {
            "default": { "__dynamicDefault": true, "value": "date" },
            "properties": {
                "name": { "default": "Ada" },
                "born": { "default": { "__dynamicDefault": true } }
            },
            "items": { "default": { "__dynamicDefault": true } },
            "oneOf": [
                { "default": { "__dynamicDefault": true } }
            ]
        }
    });

    stripDynamicDefaults(&mut schemas);

    assert!(schemas["Pet"].get("default").is_none());
    assert_eq!(schemas["Pet"]["properties"]["name"]["default"], "Ada");
    assert!(
        schemas["Pet"]["properties"]["born"]
            .get("default")
            .is_none()
    );
    assert!(schemas["Pet"]["items"].get("default").is_none());
    assert!(schemas["Pet"]["oneOf"][0].get("default").is_none());
}

#[test]
fn misc_utils_have_real_behavior() {
    assert!(isBodyParameter(&json!({ "in": "body" })));
    assert!(!isBodyParameter(&json!({ "in": "query" })));
    assert!(isBuiltInType("String"));
    assert!(isBuiltInType("boolean"));
    assert!(!isBuiltInType("UserDto"));

    assert_eq!(
        extendMetadata(json!([2, 3]), Some(json!([1]))),
        json!([1, 2, 3])
    );
    assert!(resolvePath("swagger").ends_with("swagger"));
    assert_eq!(resolvePath(""), "");
}
