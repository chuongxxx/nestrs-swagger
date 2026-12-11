//! Port map for upstream `lib/interfaces/swagger-document-options.interface.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type OperationIdFactory = Value;
pub type SwaggerDocumentOptions = Value;
