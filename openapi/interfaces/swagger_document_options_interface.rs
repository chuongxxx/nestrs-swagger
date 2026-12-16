//! Native document options mapped from NestJS Swagger's document-options interface.
#![allow(non_snake_case)]

use crate::DocumentBuilder;
use nest_core::common::InjectionToken;
use serde_json::{Map, Value};
use std::{any::TypeId, collections::HashMap, sync::Arc};
use utoipa::ToSchema;

pub type LinkNameFactory = Arc<dyn Fn(&str, &str, &str) -> String + Send + Sync>;

#[derive(Clone)]
pub(crate) struct LinkTarget {
    pub controller: TypeId,
    pub method: String,
    pub route_param: String,
}

pub type OperationIdFactory = Arc<dyn Fn(&str, &str, Option<&str>) -> String + Send + Sync>;

#[derive(Clone)]
pub struct SwaggerDocumentOptions {
    pub ignoreGlobalPrefix: bool,
    pub autoTagControllers: bool,
    pub onlyIncludeDecoratedEndpoints: bool,
    pub deepScanRoutes: bool,
    /// Empty means all modules, as in NestJS Swagger.
    pub include: Vec<InjectionToken>,
    pub operationIdFactory: Option<OperationIdFactory>,
    pub linkNameFactory: Option<LinkNameFactory>,
    /// Opt in to return-type metadata emitted by compatible controller macros.
    /// Registered models are used for DTOs; unknown/opaque types are omitted.
    pub inferResponseTypes: bool,
    /// Rust has no runtime class reflection: register schema types once, not per route.
    pub(crate) models: HashMap<TypeId, String>,
    pub(crate) schemas: Map<String, Value>,
    pub(crate) modelTypeNames: HashMap<&'static str, String>,
    pub(crate) directLinks: Vec<(String, String, LinkTarget)>,
    pub(crate) defaultGetters: HashMap<TypeId, LinkTarget>,
    pub(crate) propertyLinks: Vec<(String, String, TypeId)>,
    pub(crate) responseModels: HashMap<(TypeId, String), (String, bool)>,
}

impl Default for SwaggerDocumentOptions {
    fn default() -> Self {
        Self {
            ignoreGlobalPrefix: false,
            autoTagControllers: true,
            onlyIncludeDecoratedEndpoints: false,
            deepScanRoutes: false,
            include: Vec::new(),
            operationIdFactory: None,
            linkNameFactory: None,
            inferResponseTypes: false,
            models: HashMap::new(),
            schemas: Map::new(),
            responseModels: HashMap::new(),
            directLinks: Vec::new(),
            defaultGetters: HashMap::new(),
            propertyLinks: Vec::new(),
            modelTypeNames: HashMap::new(),
        }
    }
}

impl SwaggerDocumentOptions {
    pub fn includeModule<T: nest_core::interfaces::module_definition_interface::NativeModule>(
        &mut self,
    ) -> &mut Self {
        let token = InjectionToken::of::<T>();
        if !self.include.contains(&token) {
            self.include.push(token);
        }
        self
    }

    pub fn addModel<T: ToSchema + 'static>(&mut self) -> &mut Self {
        let name = T::name().into_owned();
        let mut builder = DocumentBuilder::new();
        builder.addSchema::<T>();
        if let Some(schemas) = builder.build()["components"]["schemas"].as_object() {
            self.schemas.extend(schemas.clone());
        }
        self.modelTypeNames
            .insert(std::any::type_name::<T>(), name.clone());
        self.models.insert(TypeId::of::<T>(), name.clone());
        self.models.insert(TypeId::of::<nest_core::Json<T>>(), name);
        self
    }
    /// Supply typed response metadata analogous to the NestJS Swagger compiler
    /// plugin. Explicit success/default responses on the handler take priority.
    /// The method's HTTP status (including HttpCode) is used.
    pub fn addResponseModel<C: 'static, T: ToSchema + 'static>(
        &mut self,
        method: impl Into<String>,
        isArray: bool,
    ) -> &mut Self {
        self.addModel::<T>();
        self.responseModels.insert(
            (TypeId::of::<C>(), method.into()),
            (T::name().into_owned(), isArray),
        );
        self
    }
    /// Typed equivalent of applying ApiLink on a target handler.
    pub fn addLink<From: ToSchema + 'static, Controller: 'static>(
        &mut self,
        field: impl Into<String>,
        method: impl Into<String>,
        routeParam: impl Into<String>,
    ) -> &mut Self {
        self.directLinks.push((
            From::name().into_owned(),
            field.into(),
            LinkTarget {
                controller: TypeId::of::<Controller>(),
                method: method.into(),
                route_param: routeParam.into(),
            },
        ));
        self
    }

    /// Typed equivalent of ApiDefaultGetter.
    pub fn addDefaultGetter<Model: 'static, Controller: 'static>(
        &mut self,
        method: impl Into<String>,
        routeParam: impl Into<String>,
    ) -> &mut Self {
        self.defaultGetters.insert(
            TypeId::of::<Model>(),
            LinkTarget {
                controller: TypeId::of::<Controller>(),
                method: method.into(),
                route_param: routeParam.into(),
            },
        );
        self
    }

    /// Link a serialized model property to another model's default getter.
    pub fn addPropertyLink<From: ToSchema + 'static, To: 'static>(
        &mut self,
        field: impl Into<String>,
    ) -> &mut Self {
        self.propertyLinks
            .push((From::name().into_owned(), field.into(), TypeId::of::<To>()));
        self
    }
}
