//! Port map for upstream `lib/services/schema-object-factory.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use crate::openapi::utils::generate_schema_util::ref_or_schema_to_value;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use utoipa::ToSchema;

pub type MyEnum = Value;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchemaObjectFactory {
    pub metadata: Value,
}
impl SchemaObjectFactory {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn createQueryOrParamSchema(&mut self) -> Value {
        self.metadata.clone()
    }
    pub fn createSchemaMetadata(&mut self, metadata: Value) -> Value {
        metadata
    }
    pub fn extractPropertyModifiers(&mut self) -> Value {
        json!({})
    }
    pub fn getTypeName<T>(&mut self) -> String
    where
        T: ToSchema,
    {
        T::name().into_owned()
    }
    pub fn isArrayCtor(&mut self, value: &Value) -> bool {
        matches!(value, Value::Array(_))
    }
    pub fn isBigInt(&mut self, value: &Value) -> bool {
        value.as_str() == Some("bigint")
    }
    pub fn isConstEnumObject(&mut self, value: &Value) -> bool {
        value.as_object().is_some_and(|object| {
            !object.is_empty()
                && object.keys().all(|key| key.parse::<usize>().is_err())
                && object
                    .values()
                    .all(|value| value.is_string() || value.is_number() || value.is_boolean())
        })
    }
    pub fn isLazyTypeFunc(&mut self, value: &Value) -> bool {
        value
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|value| value == "function")
    }
    pub fn isObjectLiteral(&mut self, value: &Value) -> bool {
        value.is_object()
    }
    pub fn isPrimitiveType(&mut self, value: &Value) -> bool {
        matches!(
            value.as_str(),
            Some("string" | "number" | "integer" | "boolean" | "array" | "object")
        )
    }

    pub fn exploreModelSchema<T>(&mut self, schemas: &mut Map<String, Value>) -> String
    where
        T: ToSchema,
    {
        let schema_name = T::name().into_owned();
        schemas.insert(schema_name.clone(), ref_or_schema_to_value(T::schema()));

        let mut referenced_schemas = Vec::new();
        T::schemas(&mut referenced_schemas);
        for (name, schema) in referenced_schemas {
            schemas.insert(name, ref_or_schema_to_value(schema));
        }

        schema_name
    }
}
