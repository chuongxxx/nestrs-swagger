//! Native document options mapped from NestJS Swagger's document-options interface.
#![allow(non_snake_case)]

use crate::DocumentBuilder;
use serde_json::{Map, Value};
use std::{any::TypeId, collections::HashMap, sync::Arc};
use utoipa::ToSchema;

pub type OperationIdFactory = Arc<dyn Fn(&str, &str, Option<&str>) -> String + Send + Sync>;

#[derive(Clone)]
pub struct SwaggerDocumentOptions {
    pub ignoreGlobalPrefix: bool,
    pub autoTagControllers: bool,
    pub operationIdFactory: Option<OperationIdFactory>,
    /// Rust has no runtime class reflection: register schema types once, not per route.
    pub(crate) models: HashMap<TypeId, String>,
    pub(crate) schemas: Map<String, Value>,
}

impl Default for SwaggerDocumentOptions {
    fn default() -> Self {
        Self {
            ignoreGlobalPrefix: false,
            autoTagControllers: true,
            operationIdFactory: None,
            models: HashMap::new(),
            schemas: Map::new(),
        }
    }
}

impl SwaggerDocumentOptions {
    pub fn addModel<T: ToSchema + 'static>(&mut self) -> &mut Self {
        let name = T::name().into_owned();
        let mut builder = DocumentBuilder::new();
        builder.addSchema::<T>();
        if let Some(schemas) = builder.build()["components"]["schemas"].as_object() {
            self.schemas.extend(schemas.clone());
        }
        self.models.insert(TypeId::of::<T>(), name.clone());
        self.models.insert(TypeId::of::<nest_core::Json<T>>(), name);
        self
    }
}
