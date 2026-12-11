use nest_swagger::openapi::*;

#[test]
fn exposes_document_builder() {
    let _builder = DocumentBuilder::new();
}

#[test]
fn validates_openapi_version_order() {
    assert!(isOas31OrLater("3.1.0"));
    assert!(!isOas31OrLater("3.0.3"));
}
