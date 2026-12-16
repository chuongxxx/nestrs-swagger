use nest_core::common::{HttpValue, Instance, IntoNativeResponse};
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
    wire_headers(address, method, path, "").await
}

async fn wire_headers(
    address: SocketAddr,
    method: &str,
    path: &str,
    extra: &str,
) -> (String, Vec<u8>) {
    let mut connection = tokio::net::TcpStream::connect(address).await.unwrap();
    connection
        .write_all(
            format!(
                "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{extra}\r\n"
            )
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
            ("swagger-ui-init.js", "application/javascript"),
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

#[tokio::test]
async fn setup_options_match_nestjs_runtime_fixture() {
    use nest_swagger::{SwaggerDocument, SwaggerRaw, SwaggerRawFormat, SwaggerSetupOptions};
    use serde_json::Value;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    let golden: Value =
        serde_json::from_str(include_str!("fixtures/swagger-12.1.3/setup.json")).unwrap();
    let doc = &golden["document"];
    let app = NestFactory::createHttp(
        Root,
        NestFactoryOptions {
            workers: 4,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    app.setGlobalPrefix("api");
    let adapter = app.getHttpAdapter();
    let factory_calls = Arc::new(AtomicUsize::new(0));
    let off_calls = Arc::new(AtomicUsize::new(0));
    let factory_doc = doc.clone();
    let factory_count = factory_calls.clone();
    SwaggerModule::setupWithOptions(
        "reference/docs",
        &app,
        SwaggerDocument::factory(move || {
            factory_count.fetch_add(1, SeqCst);
            Ok(factory_doc.clone())
        }),
        SwaggerSetupOptions {
            useGlobalPrefix: true,
            ui: Some(true),
            swaggerUiEnabled: Some(false),
            raw: SwaggerRaw::Only(vec![SwaggerRawFormat::Json]),
            jsonDocumentUrl: Some("/openapi.json".into()),
            customSiteTitle: Some("Reference".into()),
            swaggerUrl: Some("/external.json".into()),
            swaggerOptions: json!({"persistAuthorization":true}),
            customCssUrl: vec!["/extra.css".into()],
            customJs: vec!["/extra.js".into()],
            customJsStr: vec!["window.demo=true;".into()],
            patchDocumentOnRequest: Some(Arc::new(move |request, response, mut copy| {
                let adapter = adapter.clone();
                Box::pin(async move {
                    tokio::task::yield_now().await;
                    adapter
                        .setHeader(&response, "x-fixture", "patched")
                        .unwrap();
                    copy["x-tenant"] = json!(request.header("x-tenant").unwrap_or("anon"));
                    Ok(copy)
                })
            })),
            ..Default::default()
        },
    )
    .unwrap();
    SwaggerModule::setupWithOptions(
        "headless",
        &app,
        doc.clone(),
        SwaggerSetupOptions {
            swaggerUiEnabled: Some(false),
            yamlDocumentUrl: Some("/schema.yml".into()),
            ..Default::default()
        },
    )
    .unwrap();
    let off_doc = doc.clone();
    let off_count = off_calls.clone();
    SwaggerModule::setupWithOptions(
        "off",
        &app,
        SwaggerDocument::factory(move || {
            off_count.fetch_add(1, SeqCst);
            Ok(off_doc.clone())
        }),
        SwaggerSetupOptions {
            ui: Some(false),
            raw: false.into(),
            ..Default::default()
        },
    )
    .unwrap();
    SwaggerModule::setupWithOptions(
        "ui-only",
        &app,
        doc.clone(),
        SwaggerSetupOptions {
            raw: SwaggerRaw::Only(vec![]),
            ..Default::default()
        },
    )
    .unwrap();
    let asset_root = std::env::temp_dir().join(format!(
        "nestrs-swagger-native-assets-{}",
        std::process::id()
    ));
    std::fs::create_dir(&asset_root).unwrap();
    for (name, data) in [
        ("swagger-ui.css", "/* custom asset */"),
        ("LICENSE", "stock artifact"),
        ("index.html", "stock index"),
    ] {
        std::fs::write(asset_root.join(name), data).unwrap();
    }
    SwaggerModule::setupWithOptions(
        "custom",
        &app,
        doc.clone(),
        SwaggerSetupOptions {
            raw: false.into(),
            customSwaggerUiPath: Some(asset_root.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(factory_calls.load(SeqCst), 0);
    let address = app
        .listenWithOptions(0, "127.0.0.1", HttpServerOptions::default())
        .await
        .unwrap();
    for case in golden["cases"].as_array().unwrap() {
        let path = case["path"].as_str().unwrap();
        let method = case["method"].as_str().unwrap_or("GET");
        let extra = case["tenant"]
            .as_str()
            .map(|name| {
                format!(
                    "X-Tenant: {name}
"
                )
            })
            .unwrap_or_default();
        let (head, response) = wire_headers(address, method, path, &extra).await;
        let status = head
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap();
        let ui_route = path.starts_with("/api/reference/docs") && !path.ends_with("-yaml")
            || path.starts_with("/custom/")
            || path == "/ui-only/swagger-ui-init.js";
        if !cfg!(feature = "swagger-ui") && ui_route {
            assert_eq!(status, 404, "{path}");
            continue;
        }
        assert_eq!(Some(status), case["status"].as_u64(), "{path}: {head}");
        if status < 400 {
            let content_type = head
                .lines()
                .find_map(|line| line.strip_prefix("content-type: "))
                .unwrap();
            assert_eq!(
                content_type.split(';').next(),
                case["contentType"].as_str(),
                "{path}"
            );
        }
        if !case["patched"].is_null() {
            assert!(head.contains("x-fixture: patched"), "{path}");
        }
        if let Some(markers) = case["markers"].as_array() {
            let body = String::from_utf8(response.clone()).unwrap();
            for marker in markers {
                assert!(
                    body.contains(marker.as_str().unwrap()),
                    "{path}: {marker}
{body}"
                );
            }
        }
        if case["format"] == "json" {
            assert_eq!(
                serde_json::from_slice::<Value>(&response).unwrap(),
                case["value"],
                "{path}"
            );
        }
        if method == "HEAD" {
            assert_eq!(
                response.len(),
                case["bodyLength"].as_u64().unwrap() as usize,
                "{path}"
            );
            assert!(head.contains("content-length: "));
        }
        if cfg!(feature = "swagger-ui") {
            assert_eq!(
                factory_calls.load(SeqCst) as u64,
                case["factories"].as_u64().unwrap(),
                "{path}"
            );
        }
        assert_eq!(off_calls.load(SeqCst), 0);
    }
    let (a, b) = tokio::join!(
        wire_headers(
            address,
            "GET",
            "/api/openapi.json",
            "X-Tenant: concurrent-a
"
        ),
        wire_headers(
            address,
            "GET",
            "/api/openapi.json",
            "X-Tenant: concurrent-b
"
        ),
    );
    for ((_, body), who) in [(a, "concurrent-a"), (b, "concurrent-b")] {
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["x-tenant"],
            who
        );
    }
    assert_eq!(factory_calls.load(SeqCst), 1);
    app.close().await.unwrap();
    std::fs::remove_dir_all(asset_root).unwrap();
}
