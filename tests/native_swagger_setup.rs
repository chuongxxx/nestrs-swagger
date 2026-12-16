use nest_common::{HttpValue, Instance, IntoNativeResponse};
use nest_core::{
    HttpServerOptions, Module, NestFactory, NestFactoryOptions,
    interfaces::module_definition_interface::NativeModule,
    router::{
        interfaces::resolved_route_interface::ResolvedRoute,
        router_execution_context::HandlerMetadata,
    },
};
use nest_swagger::SwaggerModule;
use serde_json::json;
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[Module]
#[derive(Default)]
struct Root;

async fn wire(address: SocketAddr, method: &str, path: &str) -> (String, Vec<u8>) {
    let mut connection = tokio::net::TcpStream::connect(address).await.unwrap();
    connection
        .write_all(
            format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .await
        .unwrap();
    let mut response = Vec::new();
    tokio::time::timeout(
        Duration::from_secs(5),
        connection.read_to_end(&mut response),
    )
    .await
    .expect("HTTP response timed out")
    .unwrap();
    let delimiter = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    (
        String::from_utf8(response[..delimiter].to_vec()).unwrap(),
        response[delimiter + 4..].to_vec(),
    )
}

#[tokio::test]
async fn setup_serves_raw_documents_without_disabling_application_interceptors() {
    let app = NestFactory::createHttp(&Root::definition(), NestFactoryOptions::default())
        .await
        .unwrap();
    app.setGlobalPrefix("api");
    app.useGlobalInterceptors(vec![Arc::new(|_, next| {
        Box::pin(async move {
            let _ = next().await?;
            Ok(Arc::new(HttpValue::from("intercepted")) as Instance)
        })
    })]);
    app.registerHttpRoute(
        ResolvedRoute::new(
            "GET",
            "/health",
            HandlerMetadata::new(
                "health",
                Arc::new(|_, _, _, _| {
                    Box::pin(async { "original".to_string().into_native_response() })
                }),
            ),
        )
        .unwrap(),
    )
    .unwrap();
    // create_document() initializes the app before setup() in normal use.
    app.init().await.unwrap();
    let doc = json!({"openapi":"3.0.0","info":{"title":"Example","version":"1"},"paths":{}});
    SwaggerModule::setup("reference/docs/", &app, doc.clone()).unwrap();
    let address = app
        .listenWithOptions(0, "127.0.0.1", HttpServerOptions::default())
        .await
        .unwrap();

    let (headers, body) = wire(address, "GET", "/reference/docs-json").await;
    assert!(headers.starts_with("HTTP/1.1 200"));
    assert!(headers.contains("content-type: application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        doc
    );

    let (headers, body) = wire(address, "HEAD", "/reference/docs-json").await;
    assert!(headers.starts_with("HTTP/1.1 200"));
    assert!(body.is_empty());

    let (headers, body) = wire(address, "GET", "/reference/docs-yaml").await;
    assert!(headers.contains("content-type: text/yaml"));
    let yaml = yaml_rust2::YamlLoader::load_from_str(std::str::from_utf8(&body).unwrap()).unwrap();
    assert_eq!(yaml[0]["openapi"].as_str(), Some("3.0.0"));

    let (headers, body) = wire(address, "GET", "/health").await;
    assert!(headers.starts_with("HTTP/1.1 200"));
    assert!(std::str::from_utf8(&body).unwrap().contains("intercepted"));

    #[cfg(feature = "swagger-ui")]
    {
        for (path, script_src) in [
            ("/reference/docs?x=1", "docs/swagger-ui-init.js"),
            ("/reference/docs/", "./swagger-ui-init.js"),
        ] {
            let (headers, body) = wire(address, "GET", path).await;
            assert!(headers.starts_with("HTTP/1.1 200"));
            assert!(headers.contains("content-type: text/html"));
            assert!(std::str::from_utf8(&body).unwrap().contains(script_src));
        }
        for (name, content_type) in [
            ("swagger-ui.css", "text/css"),
            ("swagger-ui-init.js", "text/javascript"),
            ("swagger-ui-bundle.js", "text/javascript"),
            ("swagger-ui-standalone-preset.js", "text/javascript"),
            ("favicon-32x32.png", "image/png"),
            ("oauth2-redirect.html", "text/html"),
        ] {
            let (headers, body) = wire(address, "GET", &format!("/reference/docs/{name}")).await;
            assert!(headers.starts_with("HTTP/1.1 200"), "{name}: {headers}");
            assert!(headers.contains(&format!("content-type: {content_type}")));
            assert!(!body.is_empty());
        }
    }

    #[cfg(not(feature = "swagger-ui"))]
    assert!(
        wire(address, "GET", "/reference/docs")
            .await
            .0
            .starts_with("HTTP/1.1 404")
    );

    for (method, path) in [
        ("GET", "/reference/docsmith"),
        ("GET", "/reference/docs/unknown.js"),
        ("POST", "/reference/docs-json"),
    ] {
        assert!(
            wire(address, method, path)
                .await
                .0
                .starts_with("HTTP/1.1 404")
        );
    }
    app.close().await.unwrap();
}
