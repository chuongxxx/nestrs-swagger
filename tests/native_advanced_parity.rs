use nest_core::{Controller, Json, Module, NestFactory, NestFactoryOptions};
use nest_swagger::{
    ApiSchema, DocumentBuilder, SwaggerDocumentOptions, SwaggerModule, nativeMetadata,
};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(ApiSchema, Serialize)]
struct ReceiptDto {
    id: String,
}

type ReceiptList = Json<Vec<ReceiptDto>>;

#[derive(Default)]
struct AdvancedController;

#[Controller("advanced")]
#[SetMetadata("swagger/apiResponse", nativeMetadata(json!({
    "503":{"description":"Unavailable","type":"String"}
})))]
#[SetMetadata("swagger/apiProduces", nativeMetadata(json!(["application/json"])))]
impl AdvancedController {
    #[Get("file/:id.:ext")]
    fn file(&self, #[Param("id")] id: String, #[Param("ext")] ext: String) -> String {
        format!("{id}.{ext}")
    }
    #[Get("archive{/:year}")]
    fn archive(&self) -> &'static str {
        "archive"
    }
    #[Get("assets/*parts")]
    fn assets(&self) -> &'static str {
        "assets"
    }
    #[Get("legacy/*")]
    fn legacy(&self) -> &'static str {
        "legacy"
    }
    #[Get("shortcuts/*/end")]
    fn shortcuts(&self) -> &'static str {
        "shortcut"
    }
    #[Post("receipts")]
    #[HttpCode(202)]
    #[SetMetadata("swagger/apiProduces", nativeMetadata(json!(["application/vnd.receipt+json"])))]
    #[SetMetadata("swagger/apiResponse", nativeMetadata(json!({"400":{"description":"Invalid"}})))]
    fn create(&self) -> Json<ReceiptDto> {
        Json(ReceiptDto { id: "a".into() })
    }
    #[Get("receipts")]
    async fn list(&self) -> Result<ReceiptList, String> {
        Ok(Json(vec![]))
    }
    #[Get("explicit")]
    #[SetMetadata("swagger/apiResponse", nativeMetadata(json!({"204":{"description":"No content"}})))]
    fn explicit(&self) -> Json<ReceiptDto> {
        Json(ReceiptDto { id: "a".into() })
    }
    #[Post("receipt")]
    #[SetMetadata("swagger/apiWebhook", nativeMetadata(json!("receiptCreated")))]
    fn receipt(&self) -> &'static str {
        "receipt"
    }
    #[Post("event")]
    #[SetMetadata("swagger/apiWebhook", nativeMetadata(json!(true)))]
    fn event(&self) -> &'static str {
        "event"
    }
    #[Get("plain")]
    #[SetMetadata("swagger/apiResponse", nativeMetadata(json!({
      "200":{"description":"","links":{
        "receipt":{"operationId":"AdvancedController_create"},
        "dead":{"operationId":"NoSuchMethod"},
        "external":{"operationRef":"./other.yaml#/paths/~1other/get"}
      }}
    })))]
    fn plain(&self) -> &'static str {
        "plain"
    }
    #[Get("lookup/:id")]
    #[SetMetadata("swagger/apiOperation", nativeMetadata(json!({"operationId":"readReceipt"})))]
    fn lookup(&self) -> &'static str {
        "lookup"
    }
    #[Get("related/:id")]
    fn related(&self) -> &'static str {
        "related"
    }
    #[All("all")]
    fn all(&self) -> &'static str {
        "all"
    }
}

#[derive(Default)]
struct OtherController;
#[Controller("other")]
impl OtherController {
    #[Post("event")]
    #[SetMetadata("swagger/apiWebhook", nativeMetadata(json!(true)))]
    fn event(&self) -> &'static str {
        "other"
    }
}

#[derive(Default)]
#[Module(controllers = [AdvancedController, OtherController])]
struct Root;

#[tokio::test]
async fn route_tokens_webhooks_and_typed_responses_match_nestjs() {
    let app = NestFactory::createHttp(Root, NestFactoryOptions::default())
        .await
        .unwrap();
    let mut options = SwaggerDocumentOptions::default();
    fn configure_links(opts: &mut SwaggerDocumentOptions) {
        opts.addLink::<ReceiptDto, AdvancedController>("id", "lookup", "id")
            .addDefaultGetter::<ReceiptDto, AdvancedController>("related", "id")
            .addPropertyLink::<ReceiptDto, ReceiptDto>("id");
    }
    configure_links(&mut options);
    options
        .addResponseModel::<AdvancedController, ReceiptDto>("create", false)
        .addResponseModel::<AdvancedController, ReceiptDto>("list", true)
        .addResponseModel::<AdvancedController, ReceiptDto>("explicit", false);
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/swagger-12.1.3/advanced.json")).unwrap();
    fn config(version: &str) -> Value {
        let mut builder = DocumentBuilder::new();
        builder.setOpenAPIVersion(version)
            .addGlobalParameters([json!({"in":"header","name":"X-Trace","schema":{"type":"string"},"required":false})])
            .addGlobalResponse([
                json!({"status":429,"description":"Rate limit"}),
                json!({"status":503,"description":"Global fallback"}),
            ])
            .addSchemaValue("Constraints", json!({
                "type":"object",
                "properties":{
                    "example":{"type":"string","nullable":true},
                    "x-field":{"type":"number","minimum":0,"exclusiveMinimum":true},
                    "ref":{"allOf":[{"$ref":"#/components/schemas/ReceiptDto"}],"nullable":true},
                    "kind":{"type":"string","enum":["ok"],"nullable":true},
                },
                "example":{"type":"string","nullable":true},
                "x-note":{"type":"string","nullable":true},
            }));
        builder.build()
    }
    let v31 = SwaggerModule::createDocument(&app, config("3.1.0"), Some(options.clone()))
        .await
        .unwrap();
    assert_eq!(v31["paths"], fixture["paths"]);
    assert_eq!(v31["webhooks"], fixture["webhooks"]);
    assert_eq!(v31["components"]["schemas"], fixture["schemas"]);
    assert_eq!(
        json!([
            v31["components"]["parameters"],
            v31["components"]["responses"]
        ]),
        fixture["globalComponents"]
    );
    assert!(v31.get("__nestrsSwaggerGlobalParameters").is_none());
    assert!(v31.get("__nestrsSwaggerGlobalResponses").is_none());
    let v30 = SwaggerModule::createDocument(&app, config("3.0.0"), Some(options.clone()))
        .await
        .unwrap();
    let mut expected_paths = fixture["paths"].as_object().unwrap().clone();
    expected_paths.extend(fixture["legacyWebhooks"].as_object().unwrap().clone());
    assert_eq!(v30["paths"], json!(expected_paths));
    assert_eq!(
        v30["components"]["schemas"]["Constraints"],
        fixture["legacySchema"]
    );
    assert!(v30.get("webhooks").is_none());
    let v32 = SwaggerModule::createDocument(&app, config("3.2.0"), Some(options))
        .await
        .unwrap();
    let mut expected_all = fixture["paths"]["/advanced/all"]
        .as_object()
        .unwrap()
        .clone();
    expected_all.extend(fixture["all32"].as_object().unwrap().clone());
    assert_eq!(v32["paths"]["/advanced/all"], json!(expected_all));
    let has_macros = app.getRoutes().iter().any(|route| {
        route.methodName == "list"
            && route
                .methodMetadata("nest:swaggerResponseTypeName")
                .is_some()
    });
    if std::env::var_os("NEST_SWAGGER_EXPECT_RETURN_TYPES").is_some() {
        assert!(
            has_macros,
            "the opt-in procedural macro must emit return metadata"
        );
    }
    if has_macros {
        let mut inferred = SwaggerDocumentOptions::default();
        inferred.inferResponseTypes = true;
        configure_links(&mut inferred);
        inferred.addModel::<ReceiptDto>();
        let automatic = SwaggerModule::createDocument(&app, config("3.1.0"), Some(inferred))
            .await
            .unwrap();
        assert_eq!(
            automatic["paths"]["/advanced/receipts"],
            fixture["paths"]["/advanced/receipts"]
        );
        assert_eq!(
            automatic["paths"]["/advanced/explicit"],
            fixture["paths"]["/advanced/explicit"]
        );
        assert_eq!(automatic["components"]["schemas"], fixture["schemas"]);
    }
    app.close().await.unwrap();
}

#[test]
fn explicit_route_api_honors_global_defaults_without_overwriting_local_values() {
    use nest_swagger::openapi::{SwaggerController, SwaggerModule as ManualModule, SwaggerRoute};
    let mut builder = DocumentBuilder::new();
    builder
        .addGlobalParameters([
            json!({"name":"id","in":"query","description":"global"}),
            json!({"name":"trace","in":"header","schema":{"type":"string"}}),
        ])
        .addGlobalResponse([
            json!({"status":200,"description":"global"}),
            json!({"status":429,"description":"slow down"}),
        ]);
    let route = SwaggerRoute::new(
        "/item",
        "GET",
        json!({
            "parameters":[{"name":"id","in":"query","description":"local"}],
            "responses":{"200":{"description":"local"}},
        }),
    );
    let doc = ManualModule::createDocument(
        builder.build(),
        [SwaggerController::new("/").with_route(route)],
        None,
    );
    let operation = &doc["paths"]["/item"]["get"];
    assert_eq!(operation["responses"]["200"]["description"], "local");
    assert_eq!(operation["responses"]["429"]["description"], "slow down");
    assert_eq!(operation["parameters"][0]["description"], "local");
    assert_eq!(operation["parameters"][1]["name"], "trace");
    assert_eq!(operation["parameters"].as_array().unwrap().len(), 2);
}
