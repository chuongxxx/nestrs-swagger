use nest_swagger::openapi::{
    DocumentBuilder, SwaggerController, SwaggerModule, SwaggerRoute, SwaggerScanner,
};
use serde_json::json;

#[test]
fn document_builder_builds_real_openapi_document() {
    let mut builder = DocumentBuilder::new();
    let document = builder
        .setTitle("Cats")
        .setDescription("Cat API")
        .setVersion("1.2.3")
        .setOpenAPIVersion("3.1.0")
        .addBearerAuth(None, None)
        .addTag("cats", Some("Cat resources"), None, None)
        .build();

    assert_eq!(document["openapi"], "3.1.0");
    assert_eq!(document["info"]["title"], "Cats");
    assert_eq!(
        document["components"]["securitySchemes"]["bearer"]["scheme"],
        "bearer"
    );
    assert_eq!(document["tags"][0]["name"], "cats");
}

#[test]
fn scanner_turns_explicit_routes_into_paths() {
    let controller =
        SwaggerController::new("/cats")
            .with_tag("cats")
            .with_route(SwaggerRoute::new(
                "/{id}",
                "GET",
                json!({
                    "operationId": "CatsController_findOne",
                    "responses": {
                        "200": { "description": "ok" }
                    }
                }),
            ));

    let document = SwaggerScanner::new().scanApplication([controller]);

    assert_eq!(
        document["paths"]["/cats/{id}"]["get"]["operationId"],
        "CatsController_findOne"
    );
    assert_eq!(document["paths"]["/cats/{id}"]["get"]["tags"][0], "cats");
}

#[test]
fn swagger_module_merges_config_and_scanned_document() {
    let config = json!({
        "openapi": "3.0.0",
        "info": { "title": "Cats", "version": "1.0.0" },
        "components": {
            "securitySchemes": {
                "bearer": { "type": "http", "scheme": "bearer" }
            }
        }
    });
    let scanned = json!({
        "paths": {
            "/cats": {
                "get": {
                    "responses": { "200": { "description": "ok" } }
                }
            }
        },
        "components": {
            "schemas": {
                "Cat": { "type": "object" }
            }
        }
    });

    let document = SwaggerModule::createDocumentFromScanned(config, scanned, None);

    assert_eq!(document["info"]["title"], "Cats");
    assert_eq!(
        document["paths"]["/cats"]["get"]["responses"]["200"]["description"],
        "ok"
    );
    assert_eq!(document["components"]["schemas"]["Cat"]["type"], "object");
    assert_eq!(
        document["components"]["securitySchemes"]["bearer"]["scheme"],
        "bearer"
    );
}
