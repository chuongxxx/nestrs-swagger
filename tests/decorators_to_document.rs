use nest_swagger::openapi::{
    ApiBearerAuth, ApiBody, ApiConsumes, ApiOkResponse, ApiOperation, ApiParam, ApiTags,
    SwaggerController, SwaggerRoute, SwaggerScanner,
};
use serde_json::json;

#[test]
fn decorator_metadata_builds_usable_operation() {
    let route = SwaggerRoute::from_metadata(
        "/{id}",
        "post",
        [
            ApiTags(["cats"]),
            ApiOperation(json!({
                "summary": "Create cat",
                "operationId": "CatsController_create"
            })),
            ApiParam(json!({
                "name": "id",
                "schema": { "type": "string" }
            })),
            ApiConsumes(["application/json"]),
            ApiBody(json!({
                "schema": {
                    "$ref": "#/components/schemas/CreateCatDto"
                }
            })),
            ApiBearerAuth(Some("bearer")),
            ApiOkResponse(json!({
                "description": "created"
            })),
        ],
    );

    let document =
        SwaggerScanner::new().scanApplication([SwaggerController::new("/cats").with_route(route)]);
    let operation = &document["paths"]["/cats/{id}"]["post"];

    assert_eq!(operation["summary"], "Create cat");
    assert_eq!(operation["operationId"], "CatsController_create");
    assert_eq!(operation["tags"][0], "cats");
    assert_eq!(operation["parameters"][0]["name"], "id");
    assert_eq!(
        operation["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/CreateCatDto"
    );
    assert_eq!(operation["security"][0]["bearer"], json!([]));
    assert_eq!(operation["responses"]["200"]["description"], "created");
}
