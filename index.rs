pub mod openapi;

#[path = "swagger.module.rs"]
mod native_swagger_module;

#[path = "openapi-path.native.rs"]
mod native_swagger_path;

#[path = "swagger-scanner.native.rs"]
mod native_swagger_scanner;

pub use native_swagger_module::SwaggerModule;
pub use native_swagger_scanner::nativeMetadata;
pub use openapi::*;

#[path = "swagger-setup.native.rs"]
mod native_swagger_setup;

pub use native_swagger_setup::{
    SwaggerDocument, SwaggerDocumentFactory, SwaggerDocumentPatch, SwaggerRaw, SwaggerRawFormat,
    SwaggerSetupOptions,
};
