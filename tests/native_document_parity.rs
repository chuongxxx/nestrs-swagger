use nest_core::{Controller, Module, NestFactory, NestFactoryOptions};
use nest_swagger::{
    ApiSchema, DocumentBuilder, SwaggerDocumentOptions, SwaggerModule, nativeMetadata,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Serialize, Deserialize, ApiSchema)]
struct CreateCatDto {
    name: String,
}

#[derive(Default)]
struct CatsController;

#[Controller("cats")]
impl CatsController {
    #[Get(":id")]
    #[HttpCode(202)]
    #[SetMetadata("swagger/apiOperation", nativeMetadata(json!({"summary":"Find a cat"})))]
    fn find(&self, #[Param("id")] id: i32, #[Query("q")] q: String) -> nest_core::Json<Value> {
        nest_core::Json(json!({"id":id,"q":q}))
    }

    #[Post("")]
    fn create(&self, #[Body] dto: CreateCatDto) -> nest_core::Json<CreateCatDto> {
        nest_core::Json(dto)
    }

    #[Get("hidden")]
    #[SetMetadata("swagger/apiExcludeEndpoint", nativeMetadata(json!({"disable":true})))]
    fn hidden(&self) -> String {
        "hidden".into()
    }
}

#[Module(controllers = [CatsController])]
#[derive(Default)]
struct Root;

#[tokio::test]
async fn native_document_matches_nestjs_12_1_3() {
    let app = NestFactory::createHttp(Root, NestFactoryOptions::default())
        .await
        .unwrap();
    app.setGlobalPrefix("api");
    let mut builder = DocumentBuilder::new();
    builder.setTitle("Cats").setVersion("1");
    let config = builder.build();
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/swagger-12.1.3/document.json")).unwrap();

    let mut options = SwaggerDocumentOptions::default();
    options.addModel::<CreateCatDto>();
    let defaults = SwaggerModule::createDocument(&app, config.clone(), Some(options.clone()))
        .await
        .unwrap();
    assert_eq!(
        defaults["paths"], expected["defaults"]["paths"],
        "default route metadata"
    );
    assert_eq!(
        defaults["components"], expected["defaults"]["components"],
        "default DTO schemas"
    );

    options.ignoreGlobalPrefix = true;
    options.autoTagControllers = false;
    options.operationIdFactory = Some(Arc::new(|ctrl, method, _| format!("{ctrl}.{method}")));
    let actual = SwaggerModule::createDocument(&app, config, Some(options))
        .await
        .unwrap();
    assert_eq!(
        actual["paths"], expected["customized"]["paths"],
        "customized route metadata"
    );
    assert_eq!(
        actual["components"], expected["customized"]["components"],
        "customized DTO schemas"
    );
    SwaggerModule::setup("docs", &app, defaults.clone()).unwrap();
    let address = app
        .listenWithOptions(0, "127.0.0.1", nest_core::HttpServerOptions::default())
        .await
        .unwrap();
    let mut socket = tokio::net::TcpStream::connect(address).await.unwrap();
    socket
        .write_all(b"GET /docs-json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut response = String::new();
    tokio::time::timeout(Duration::from_secs(5), socket.read_to_string(&mut response))
        .await
        .expect("HTTP response timed out")
        .unwrap();
    let (headers, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(headers.starts_with("HTTP/1.1 200"));
    assert_eq!(serde_json::from_str::<Value>(body).unwrap(), defaults);
    app.close().await.unwrap();
}

#[derive(Serialize, ApiSchema)]
struct CatalogItemDto {
    title: String,
}

#[derive(Default)]
struct CatalogController;

#[Controller(path = "catalog", version = ["1", "2"])]
#[SetMetadata("swagger/apiUseTags", nativeMetadata(json!(["catalog"])))]
#[SetMetadata("swagger/apiSecurity", nativeMetadata(json!([{"bearer":[]}])))]
#[SetMetadata("swagger/apiHeaders", nativeMetadata(json!([
    {"name":"X-Tenant","required":false,"in":"header","description":"Tenant","schema":{"type":"string"}}
])))]
#[SetMetadata("swagger/apiExtension", nativeMetadata(json!({"x-source":"catalog"})))]
impl CatalogController {
    #[Get(["alpha/:id", "beta/:id"])]
    #[SetMetadata("swagger/apiIncludeEndpoint", nativeMetadata(json!({"disable":true})))]
    #[SetMetadata("swagger/apiUseTags", nativeMetadata(json!(["lookup"])))]
    #[SetMetadata("swagger/apiSecurity", nativeMetadata(json!([{"workspace":["catalog:read"]}])))]
    #[SetMetadata("swagger/apiOperation", nativeMetadata(json!({"summary":"Find item"})))]
    #[SetMetadata("swagger/apiExtension", nativeMetadata(json!({"x-source":"lookup"})))]
    #[SetMetadata("swagger/apiParameters", nativeMetadata(json!([
        {"name":"X-Client","required":true,"in":"header","schema":{"type":"string"}},
        {"name":"q","required":false,"in":"query","description":"Search term","schema":{"type":"string","minLength":2}}
    ])))]
    #[SetMetadata("swagger/apiProduces", nativeMetadata(json!(["application/vnd.fixture+json","application/json"])))]
    #[SetMetadata("swagger/apiResponse", nativeMetadata(json!({"200":{"description":"Found","schema":{"type":"string"}}})))]
    fn find(&self, #[Param("id")] id: u64, #[Query("q")] q: String) -> String {
        format!("{id}:{q}")
    }

    #[Get("items")]
    #[SetMetadata("swagger/apiResponse", nativeMetadata(json!({
        "200":{"description":"Items","type":"CatalogItemDto","isArray":true}
    })))]
    fn items(&self) -> nest_core::Json<Vec<CatalogItemDto>> {
        nest_core::Json(vec![CatalogItemDto {
            title: "Item".into(),
        }])
    }

    #[Post("upload")]
    #[SetMetadata("swagger/apiConsumes", nativeMetadata(json!(["application/xml","application/json"])))]
    #[SetMetadata("swagger/apiParameters", nativeMetadata(json!([
        {"in":"body","required":false,"description":"Item data","schema":{"type":"object","properties":{"title":{"type":"string"}}}}
    ])))]
    fn upload(&self) -> String {
        "stored".into()
    }
}

#[Module(controllers = [CatalogController])]
#[derive(Default)]
struct CatalogModule;

#[tokio::test]
async fn native_scanner_honors_explicit_metadata_and_versioned_aliases() {
    use nest_core::{VersioningType, application_config::VersioningOptions};
    let app = NestFactory::createHttp(CatalogModule, NestFactoryOptions::default())
        .await
        .unwrap();
    app.setGlobalPrefix("api");
    app.getConfig().enableVersioning(VersioningOptions {
        strategy: VersioningType::UriPrefix(Some("rev".into())),
        defaultVersion: vec![],
    });
    let mut builder = DocumentBuilder::new();
    builder.setTitle("Catalog").setVersion("1");
    let config = builder.build();
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/swagger-12.1.3/scanner.json")).unwrap();
    let mut options = SwaggerDocumentOptions::default();
    options.addModel::<CatalogItemDto>();
    let defaults = SwaggerModule::createDocument(&app, config.clone(), Some(options.clone()))
        .await
        .unwrap();
    assert_eq!(defaults["paths"], expected["defaults"]);
    assert_eq!(defaults["components"]["schemas"], expected["schemas"]);
    options.onlyIncludeDecoratedEndpoints = true;
    let filtered = SwaggerModule::createDocument(&app, config, Some(options))
        .await
        .unwrap();
    assert_eq!(filtered["paths"], expected["filtered"]);
    app.close().await.unwrap();
}

#[derive(Default)]
struct BranchController;
#[Controller("branches")]
impl BranchController {
    #[Get]
    fn list(&self) -> &'static str {
        "branch"
    }
}

#[derive(Default)]
struct OtherController;
#[Controller("other")]
impl OtherController {
    #[Get]
    fn list(&self) -> &'static str {
        "other"
    }
}

#[derive(Default)]
struct LeafController;
#[Controller("leaf")]
impl LeafController {
    #[Get]
    fn list(&self) -> &'static str {
        "leaf"
    }
}

#[Module(controllers = [LeafController])]
#[derive(Default)]
struct LeafModule;
#[Module(imports = [LeafModule], controllers = [BranchController])]
#[derive(Default)]
struct BranchModule;
#[Module(imports = [BranchModule], controllers = [OtherController])]
#[derive(Default)]
struct IncludeModule;

#[tokio::test]
async fn native_module_selection_matches_nestjs_deep_scan() {
    let app = NestFactory::createHttp(IncludeModule, NestFactoryOptions::default())
        .await
        .unwrap();
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/swagger-12.1.3/include.json")).unwrap();
    let config = DocumentBuilder::new().build();
    let mut opts = SwaggerDocumentOptions::default();
    opts.includeModule::<IncludeModule>();
    let shallow = SwaggerModule::createDocument(&app, config.clone(), Some(opts.clone()))
        .await
        .unwrap();
    assert_eq!(shallow["paths"], fixture["shallow"]);
    opts.deepScanRoutes = true;
    let deep = SwaggerModule::createDocument(&app, config, Some(opts))
        .await
        .unwrap();
    assert_eq!(deep["paths"], fixture["deep"]);
    app.close().await.unwrap();
}
