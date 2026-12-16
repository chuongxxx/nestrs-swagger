use nest_swagger::{ApiSchema, SwaggerDocumentOptions, utoipa};

#[derive(ApiSchema)]
#[allow(dead_code)]
struct ViaSwaggerReExport {
    value: String,
}

#[test]
fn schema_derive_resolves_utoipa_from_swagger_reexport() {
    let mut options = SwaggerDocumentOptions::default();
    options.addModel::<ViaSwaggerReExport>();
}
