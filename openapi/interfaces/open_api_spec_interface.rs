//! Port map for upstream `lib/interfaces/open-api-spec.interface.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type ApiTagOptions = Value;
pub type BaseParameterObject = Value;
pub type CallbackObject = Value;
pub type CallbacksObject = Value;
pub type ComponentsObject = Value;
pub type ContactObject = Value;
pub type ContentObject = Value;
pub type DiscriminatorObject = Value;
pub type EncodingObject = Value;
pub type EncodingPropertyObject = Value;
pub type ExampleObject = Value;
pub type ExamplesObject = Value;
pub type ExtensionLocation = Value;
pub type ExternalDocumentationObject = Value;
pub type HeaderObject = Value;
pub type HeadersObject = Value;
pub type InfoObject = Value;
pub type LicenseObject = Value;
pub type LinkObject = Value;
pub type LinkParametersObject = Value;
pub type LinksObject = Value;
pub type MediaTypeObject = Value;
pub type OAuthFlowObject = Value;
pub type OAuthFlowsObject = Value;
pub type OpenAPIFormat = Value;
pub type OpenAPIObject = Value;
pub type OperationObject = Value;
pub type ParameterLocation = Value;
pub type ParameterObject = Value;
pub type ParameterStyle = Value;
pub type PathItemObject = Value;
pub type PathsObject = Value;
pub type ReferenceObject = Value;
pub type RequestBodyObject = Value;
pub type ResponseObject = Value;
pub type ResponsesObject = Value;
pub type SchemaObject = Value;
pub type SchemasObject = Value;
pub type ScopesObject = Value;
pub type SecurityRequirementObject = Value;
pub type SecuritySchemeObject = Value;
pub type SecuritySchemeType = Value;
pub type ServerObject = Value;
pub type ServerVariableObject = Value;
pub type TagObject = Value;
pub type WebhooksObject = Value;
pub type XmlObject = Value;
