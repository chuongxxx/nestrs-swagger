//! Port map for upstream `lib/utils/generate-schema.util.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde_json::{Map, Value, json};
use utoipa::ToSchema;

pub fn generateSchema<T>() -> Value
where
    T: ToSchema,
{
    generateSchemaWithExtra::<T>(Map::new())
}

pub fn generateSchemaWithExtra<T>(extra_schemas: Map<String, Value>) -> Value
where
    T: ToSchema,
{
    let mut schemas = Map::new();
    schemas.extend(extra_schemas);
    let schema = ref_or_schema_to_value(T::schema());
    schemas.insert(T::name().into_owned(), schema.clone());

    let mut referenced_schemas = Vec::new();
    T::schemas(&mut referenced_schemas);
    for (name, schema) in referenced_schemas {
        schemas.insert(name, ref_or_schema_to_value(schema));
    }

    json!({
        "schema": schema,
        "schemas": Value::Object(schemas),
    })
}

pub fn generate_schema<T>() -> Value
where
    T: ToSchema,
{
    generateSchema::<T>()
}

pub fn generate_schema_with_extra<T>(extra_schemas: Map<String, Value>) -> Value
where
    T: ToSchema,
{
    generateSchemaWithExtra::<T>(extra_schemas)
}

pub(crate) fn ref_or_schema_to_value(
    schema: utoipa::openapi::RefOr<utoipa::openapi::schema::Schema>,
) -> Value {
    serde_json::to_value(schema).unwrap_or_else(|_| json!({}))
}
