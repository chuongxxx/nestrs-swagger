use nest_swagger::openapi::storages::{GlobalParametersStorageHost, GlobalResponsesStorageHost};
use serde_json::json;

#[test]
fn global_parameters_storage_adds_reads_and_clears() {
    let mut storage = GlobalParametersStorageHost::new();

    storage.add([
        json!({ "name": "x-request-id", "in": "header" }),
        json!({ "name": "tenant", "in": "query" }),
    ]);

    assert_eq!(storage.getAll().len(), 2);
    assert_eq!(storage.getAll()[0]["name"], "x-request-id");

    storage.clear();
    assert!(storage.getAll().is_empty());
}

#[test]
fn global_responses_storage_merges_maps_and_clears() {
    let mut storage = GlobalResponsesStorageHost::new();

    storage.add(json!({
        "401": { "description": "unauthorized" }
    }));
    storage.add(json!({
        "403": { "description": "forbidden" }
    }));

    assert_eq!(storage.getAll()["401"]["description"], "unauthorized");
    assert_eq!(storage.getAll()["403"]["description"], "forbidden");

    storage.clear();
    assert_eq!(storage.getAll(), json!({}));
}
