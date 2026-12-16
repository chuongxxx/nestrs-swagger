#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]

pub use swagger_macros::{ApiController, ApiDto, api_controller, api_dto};
pub use utoipa::ToSchema as ApiSchema;
pub use utoipa::ToSchema;
/// Makes schema derives available to DTO modules without a separate Utoipa dependency.
pub use utoipa;

pub mod constants;
pub mod decorators;
pub mod document_builder;
pub mod interfaces;
pub mod swagger_module;
pub mod type_helpers;
pub mod utils;

pub mod explorers;
pub mod extra;
pub mod fixtures;
pub mod plugin;
pub mod services;
pub mod storages;
pub mod swagger_explorer;
pub mod swagger_scanner;
pub mod swagger_transformer;
pub mod swagger_ui;
pub mod types;

pub use constants::*;
pub use decorators::*;
pub use document_builder::*;
pub use interfaces::*;
pub use swagger_module::*;
pub use swagger_scanner::{SwaggerController, SwaggerRoute, SwaggerScanner};
pub use type_helpers::*;
pub use utils::*;
