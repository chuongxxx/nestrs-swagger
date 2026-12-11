//! Port map for upstream `lib/plugin/plugin-constants.ts`.
#![allow(non_snake_case, dead_code)]

pub const OPENAPI_NAMESPACE_VALUE: &str = "openapi";
pub const OPENAPI_PACKAGE_NAME_VALUE: &str = "@nestjs/swagger";
pub const METADATA_FACTORY_NAME_VALUE: &str = "_OPENAPI_METADATA_FACTORY";

pub fn METADATA_FACTORY_NAME() -> &'static str {
    METADATA_FACTORY_NAME_VALUE
}

pub fn OPENAPI_NAMESPACE() -> &'static str {
    OPENAPI_NAMESPACE_VALUE
}

pub fn OPENAPI_PACKAGE_NAME() -> &'static str {
    OPENAPI_PACKAGE_NAME_VALUE
}
