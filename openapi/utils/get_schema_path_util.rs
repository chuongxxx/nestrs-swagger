//! Port map for upstream `lib/utils/get-schema-path.util.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde_json::{Value, json};
use utoipa::ToSchema;

pub fn getSchemaPath(model: impl AsRef<str>) -> String {
    format!("#/components/schemas/{}", model.as_ref())
}

pub fn get_schema_path<T>() -> String
where
    T: ToSchema,
{
    getSchemaPath(T::name())
}

pub fn refs<I, T>(models: I) -> Value
where
    I: IntoIterator<Item = T>,
    T: AsRef<str>,
{
    Value::Array(
        models
            .into_iter()
            .map(|model| json!({ "$ref": getSchemaPath(model) }))
            .collect(),
    )
}

pub fn refs_for<T>() -> Value
where
    T: ToSchema,
{
    json!([{ "$ref": get_schema_path::<T>() }])
}

pub fn schema_ref<T>() -> Value
where
    T: ToSchema,
{
    json!({ "$ref": get_schema_path::<T>() })
}
