use nest_swagger::openapi::swagger_ui::{
    buildJSInitOptions, buildSwaggerHTML, buildSwaggerInitJS, serialize_document_json,
    serialize_document_yaml,
};
use serde_json::json;

#[test]
fn build_js_init_options_serializes_pretty_json_assignment() {
    let options = json!({
        "swaggerDoc": { "openapi": "3.0.0", "paths": {} },
        "swaggerUrl": "/docs-json",
        "customOptions": { "deepLinking": false }
    });

    let js = buildJSInitOptions(&options);

    assert!(js.starts_with("let options = {\n"));
    assert!(js.contains("\"swaggerUrl\": \"/docs-json\""));
    assert!(js.contains("\"deepLinking\": false"));
}

#[test]
fn build_swagger_init_js_injects_document_url_and_custom_options() {
    let document = json!({
        "openapi": "3.0.0",
        "info": { "title": "Cats", "version": "1.0.0" },
        "paths": {}
    });
    let options = json!({
        "swaggerUrl": "/api-json",
        "swaggerOptions": {
            "displayRequestDuration": true,
            "persistAuthorization": true
        }
    });

    let js = buildSwaggerInitJS(&document, &options);

    assert!(js.contains("window.onload = function()"));
    assert!(js.contains("\"swaggerUrl\": \"/api-json\""));
    assert!(js.contains("\"displayRequestDuration\": true"));
    assert!(js.contains("let ui = SwaggerUIBundle(swaggerOptions)"));
}

#[test]
fn build_swagger_html_matches_upstream_replacements() {
    let options = json!({
        "customCss": ".swagger-ui { color: red; }",
        "customJs": ["/a.js", "/b.js"],
        "customJsStr": "window.extra = true;",
        "customCssUrl": "/theme.css",
        "customfavIcon": "/favicon.ico",
        "customSiteTitle": "API Docs",
        "explorer": false
    });

    let html = buildSwaggerHTML("./docs/", &options);

    assert!(html.contains("<title>API Docs</title>"));
    assert!(html.contains("<link rel='icon' href='/favicon.ico' />"));
    assert!(html.contains("<script src=\"./docs/swagger-ui-bundle.js\"> </script>"));
    assert!(html.contains("<script src='/a.js'></script>\n<script src='/b.js'></script>"));
    assert!(html.contains("<script>window.extra = true;</script>"));
    assert!(html.contains("<link href='/theme.css' rel='stylesheet'>"));
    assert!(html.contains(".swagger-ui .topbar .download-url-wrapper { display: none }"));
}

#[test]
fn serializes_documents_to_json_and_yaml() {
    let document = json!({
        "openapi": "3.0.0",
        "info": { "title": "Cats", "version": "1.0.0" },
        "paths": {},
        "servers": [{ "url": "https://example.test" }]
    });

    assert_eq!(serialize_document_json(&document), document.to_string());

    let yaml = serialize_document_yaml(&document).expect("document should serialize to YAML");
    assert!(yaml.contains("openapi: 3.0.0"));
    assert!(yaml.contains("title: Cats"));
    assert!(yaml.contains("https://example.test"));
}
