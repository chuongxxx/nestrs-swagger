//! Port map for upstream `lib/interfaces/schema-object-metadata.interface.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type EnumAllowedTypes = Value;
pub type SchemaObjectMetadata = Value;
