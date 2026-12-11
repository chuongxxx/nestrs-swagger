//! Port map for upstream `lib/constants.ts`.
#![allow(non_snake_case)]

use serde_json::{Value, json};

pub const DECORATORS_PREFIX: &str = "swagger";

pub mod decorator_keys {
    pub const API_OPERATION: &str = "swagger/apiOperation";
    pub const API_RESPONSE: &str = "swagger/apiResponse";
    pub const API_PRODUCES: &str = "swagger/apiProduces";
    pub const API_CONSUMES: &str = "swagger/apiConsumes";
    pub const API_TAGS: &str = "swagger/apiUseTags";
    pub const API_WEBHOOK: &str = "swagger/apiWebhook";
    pub const API_CALLBACKS: &str = "swagger/apiCallbacks";
    pub const API_PARAMETERS: &str = "swagger/apiParameters";
    pub const API_HEADERS: &str = "swagger/apiHeaders";
    pub const API_MODEL_PROPERTIES: &str = "swagger/apiModelProperties";
    pub const API_MODEL_PROPERTIES_ARRAY: &str = "swagger/apiModelPropertiesArray";
    pub const API_SECURITY: &str = "swagger/apiSecurity";
    pub const API_EXCLUDE_ENDPOINT: &str = "swagger/apiExcludeEndpoint";
    pub const API_INCLUDE_ENDPOINT: &str = "swagger/apiIncludeEndpoint";
    pub const API_EXCLUDE_CONTROLLER: &str = "swagger/apiExcludeController";
    pub const API_EXTRA_MODELS: &str = "swagger/apiExtraModels";
    pub const API_EXTENSION: &str = "swagger/apiExtension";
    pub const API_SCHEMA: &str = "swagger/apiSchema";
    pub const API_DEFAULT_GETTER: &str = "swagger/apiDefaultGetter";
    pub const API_LINK: &str = "swagger/apiLink";
}

pub fn DECORATORS() -> Value {
    json!({
        "API_OPERATION": decorator_keys::API_OPERATION,
        "API_RESPONSE": decorator_keys::API_RESPONSE,
        "API_PRODUCES": decorator_keys::API_PRODUCES,
        "API_CONSUMES": decorator_keys::API_CONSUMES,
        "API_TAGS": decorator_keys::API_TAGS,
        "API_WEBHOOK": decorator_keys::API_WEBHOOK,
        "API_CALLBACKS": decorator_keys::API_CALLBACKS,
        "API_PARAMETERS": decorator_keys::API_PARAMETERS,
        "API_HEADERS": decorator_keys::API_HEADERS,
        "API_MODEL_PROPERTIES": decorator_keys::API_MODEL_PROPERTIES,
        "API_MODEL_PROPERTIES_ARRAY": decorator_keys::API_MODEL_PROPERTIES_ARRAY,
        "API_SECURITY": decorator_keys::API_SECURITY,
        "API_EXCLUDE_ENDPOINT": decorator_keys::API_EXCLUDE_ENDPOINT,
        "API_INCLUDE_ENDPOINT": decorator_keys::API_INCLUDE_ENDPOINT,
        "API_EXCLUDE_CONTROLLER": decorator_keys::API_EXCLUDE_CONTROLLER,
        "API_EXTRA_MODELS": decorator_keys::API_EXTRA_MODELS,
        "API_EXTENSION": decorator_keys::API_EXTENSION,
        "API_SCHEMA": decorator_keys::API_SCHEMA,
        "API_DEFAULT_GETTER": decorator_keys::API_DEFAULT_GETTER,
        "API_LINK": decorator_keys::API_LINK,
    })
}
