//! Port map for upstream `lib/services/decorators-properties.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum decoratorsPropertiesMappingType {
    DIRECT,
    INDIRECT_VALUE,
    INDIRECT_ARGUMENT,
}
impl Default for decoratorsPropertiesMappingType {
    fn default() -> Self {
        Self::DIRECT
    }
}
pub fn decoratorsProperties() -> Value {
    json!([
        { "mappingType": decoratorsPropertiesMappingType::DIRECT, "decorator": "Min", "property": "minimum", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::DIRECT, "decorator": "Max", "property": "maximum", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::DIRECT, "decorator": "MinLength", "property": "minLength", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::DIRECT, "decorator": "MaxLength", "property": "maxLength", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "ArrayNotEmpty", "property": "minItems", "value": 1 },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsPositive", "property": "minimum", "value": 1 },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsNegative", "property": "maximum", "value": -1 },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "ArrayUnique", "property": "uniqueItems", "value": true },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsBase64", "property": "format", "value": "base64" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsCreditCard", "property": "format", "value": "credit-card" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsCurrency", "property": "format", "value": "currency" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsEmail", "property": "format", "value": "email" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsJSON", "property": "format", "value": "json" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsUrl", "property": "format", "value": "uri" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsUUID", "property": "format", "value": "uuid" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsMobilePhone", "property": "format", "value": "mobile-phone" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsAscii", "property": "pattern", "value": "^[\\x00-\\x7F]+$" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsHexColor", "property": "pattern", "value": "^#?([0-9A-F]{3}|[0-9A-F]{4}|[0-9A-F]{6}|[0-9A-F]{8})$" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_VALUE, "decorator": "IsHexadecimal", "property": "pattern", "value": "^(0x|0h)?[0-9A-F]+$" },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_ARGUMENT, "decorator": "ArrayMinSize", "property": "minItems", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_ARGUMENT, "decorator": "ArrayMaxSize", "property": "maxItems", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_ARGUMENT, "decorator": "IsDivisibleBy", "property": "multipleOf", "value": null },
        { "mappingType": decoratorsPropertiesMappingType::INDIRECT_ARGUMENT, "decorator": "Contains", "property": "pattern", "value": null }
    ])
}
