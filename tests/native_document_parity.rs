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
