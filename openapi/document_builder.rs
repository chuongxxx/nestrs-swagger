//! Port map for upstream `lib/document-builder.ts`.
#![allow(non_snake_case)]

use serde_json::{Map, Value, json};
use utoipa::ToSchema;

use crate::openapi::fixtures::build_document_base;
use crate::openapi::services::SchemaObjectFactory;

pub(crate) const GLOBAL_PARAMETERS: &str = "__nestrsSwaggerGlobalParameters";
pub(crate) const GLOBAL_RESPONSES: &str = "__nestrsSwaggerGlobalResponses";

#[derive(Debug, Clone)]
pub struct DocumentBuilder {
    document: Value,
}

impl Default for DocumentBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentBuilder {
    pub fn new() -> Self {
        Self {
            document: build_document_base(),
        }
    }

    pub fn setTitle(&mut self, title: impl Into<String>) -> &mut Self {
        self.document["info"]["title"] = Value::String(title.into());
        self
    }

    pub fn setDescription(&mut self, description: impl Into<String>) -> &mut Self {
        self.document["info"]["description"] = Value::String(description.into());
        self
    }

    pub fn setVersion(&mut self, version: impl Into<String>) -> &mut Self {
        self.document["info"]["version"] = Value::String(version.into());
        self
    }

    pub fn setTermsOfService(&mut self, terms_of_service: impl Into<String>) -> &mut Self {
        self.document["info"]["termsOfService"] = Value::String(terms_of_service.into());
        self
    }

    pub fn setContact(
        &mut self,
        name: impl Into<String>,
        url: impl Into<String>,
        email: impl Into<String>,
    ) -> &mut Self {
        self.document["info"]["contact"] = json!({
            "name": name.into(),
            "url": url.into(),
            "email": email.into(),
        });
        self
    }

    pub fn setLicense(&mut self, name: impl Into<String>, url: impl Into<String>) -> &mut Self {
        self.document["info"]["license"] = json!({
            "name": name.into(),
            "url": url.into(),
        });
        self
    }

    pub fn setOpenAPIVersion(&mut self, version: impl Into<String>) -> &mut Self {
        let version = version.into();
        let valid = version.split('.').count() == 3
            && version
                .split('.')
                .all(|segment| !segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit()));
        if valid {
            self.document["openapi"] = Value::String(version);
        }
        self
    }

    pub fn addServer(
        &mut self,
        url: impl Into<String>,
        description: Option<impl Into<String>>,
        variables: Option<Value>,
        server_extra_properties: Option<Value>,
    ) -> &mut Self {
        let mut server = Map::new();
        server.insert("url".to_owned(), Value::String(url.into()));
        if let Some(description) = description {
            server.insert("description".to_owned(), Value::String(description.into()));
        }
        if let Some(variables) = variables {
            server.insert("variables".to_owned(), variables);
        }
        if let Some(Value::Object(extra)) = server_extra_properties {
            for (key, value) in extra {
                if key != "url" && key != "description" && key != "variables" {
                    server.insert(key, value);
                }
            }
        }
        self.document["servers"]
            .as_array_mut()
            .expect("document servers must be an array")
            .push(Value::Object(server));
        self
    }

    pub fn setExternalDoc(
        &mut self,
        description: impl Into<String>,
        url: impl Into<String>,
    ) -> &mut Self {
        self.document["externalDocs"] = json!({
            "description": description.into(),
            "url": url.into(),
        });
        self
    }

    pub fn setBasePath(&mut self, _path: impl Into<String>) -> &mut Self {
        self
    }

    pub fn addTag(
        &mut self,
        name: impl Into<String>,
        description: Option<impl Into<String>>,
        external_docs: Option<Value>,
        options: Option<Value>,
    ) -> &mut Self {
        let mut tag = Map::new();
        tag.insert("name".to_owned(), Value::String(name.into()));
        tag.insert(
            "description".to_owned(),
            Value::String(description.map(Into::into).unwrap_or_default()),
        );
        if let Some(external_docs) = external_docs {
            tag.insert("externalDocs".to_owned(), external_docs);
        }
        if let Some(Value::Object(options)) = options {
            for key in ["summary", "parent", "kind"] {
                if let Some(value) = options.get(key) {
                    tag.insert(key.to_owned(), value.clone());
                }
            }
        }
        self.document["tags"]
            .as_array_mut()
            .expect("document tags must be an array")
            .push(Value::Object(tag));
        self
    }

    pub fn addExtension(
        &mut self,
        extension_key: impl Into<String>,
        extension_properties: Value,
        location: Option<&str>,
    ) -> Result<&mut Self, String> {
        let extension_key = extension_key.into();
        if !extension_key.starts_with("x-") {
            return Err(
                "Extension key is not prefixed. Please ensure you prefix it with `x-`.".to_owned(),
            );
        }
        match location.unwrap_or("root") {
            "root" => {
                self.document[&extension_key] = extension_properties;
            }
            "info" => {
                self.document["info"][&extension_key] = extension_properties;
            }
            other => return Err(format!("Unsupported extension location `{other}`")),
        }
        Ok(self)
    }

    pub fn addSecurity(&mut self, name: impl Into<String>, options: Value) -> &mut Self {
        ensure_object_path(&mut self.document, &["components", "securitySchemes"]);
        let name = name.into();
        self.document["components"]["securitySchemes"]
            .as_object_mut()
            .expect("securitySchemes must be an object")
            .insert(name, options);
        self
    }

    pub fn addSecurityRequirements(
        &mut self,
        name: impl Into<SecurityRequirementInput>,
        requirements: impl IntoIterator<Item = impl Into<String>>,
    ) -> &mut Self {
        let requirement = match name.into() {
            SecurityRequirementInput::Name(name) => {
                json!({ name: requirements.into_iter().map(Into::into).collect::<Vec<_>>() })
            }
            SecurityRequirementInput::Object(value) => value,
        };
        if !self.document.get("security").is_some_and(Value::is_array) {
            self.document["security"] = json!([]);
        }
        self.document["security"]
            .as_array_mut()
            .expect("security must be an array")
            .push(requirement);
        self
    }

    pub fn addBearerAuth(&mut self, options: Option<Value>, name: Option<&str>) -> &mut Self {
        let mut security = json!({
            "type": "http",
            "scheme": "bearer",
            "bearerFormat": "JWT"
        });
        merge_object(
            &mut security,
            options.unwrap_or_else(|| json!({"type": "http"})),
        );
        self.addSecurity(name.unwrap_or("bearer"), security)
    }

    pub fn addOAuth2(&mut self, options: Option<Value>, name: Option<&str>) -> &mut Self {
        let mut security = json!({
            "type": "oauth2",
            "flows": {}
        });
        merge_object(
            &mut security,
            options.unwrap_or_else(|| json!({"type": "oauth2"})),
        );
        self.addSecurity(name.unwrap_or("oauth2"), security)
    }

    pub fn addApiKey(&mut self, options: Option<Value>, name: Option<&str>) -> &mut Self {
        let name = name.unwrap_or("api_key");
        let mut security = json!({
            "type": "apiKey",
            "in": "header",
            "name": name
        });
        merge_object(
            &mut security,
            options.unwrap_or_else(|| json!({"type": "apiKey"})),
        );
        self.addSecurity(name, security)
    }

    pub fn addBasicAuth(&mut self, options: Option<Value>, name: Option<&str>) -> &mut Self {
        let mut security = json!({
            "type": "http",
            "scheme": "basic"
        });
        merge_object(
            &mut security,
            options.unwrap_or_else(|| json!({"type": "http"})),
        );
        self.addSecurity(name.unwrap_or("basic"), security)
    }

    pub fn addCookieAuth(
        &mut self,
        cookie_name: Option<&str>,
        options: Option<Value>,
        security_name: Option<&str>,
    ) -> &mut Self {
        let mut security = json!({
            "type": "apiKey",
            "in": "cookie",
            "name": cookie_name.unwrap_or("connect.sid")
        });
        merge_object(
            &mut security,
            options.unwrap_or_else(|| json!({"type": "apiKey"})),
        );
        self.addSecurity(security_name.unwrap_or("cookie"), security)
    }

    /// Add responses to every operation. To define reusable components
    /// instead, supply a `components.responses` map in the document config.
    pub fn addGlobalResponse(&mut self, responses: impl IntoIterator<Item = Value>) -> &mut Self {
        ensure_object_path(&mut self.document, &[GLOBAL_RESPONSES]);
        for response in responses {
            let Value::Object(mut entry) = response else {
                continue;
            };
            let status = entry
                .shift_remove("status")
                .as_ref()
                .and_then(status_key)
                .unwrap_or_else(|| "default".to_owned());
            entry.entry("description").or_insert_with(|| json!(""));
            self.document[GLOBAL_RESPONSES][status] = Value::Object(entry);
        }
        self
    }

    /// Add parameters to every operation, letting local declarations win.
    pub fn addGlobalParameters(
        &mut self,
        parameters: impl IntoIterator<Item = Value>,
    ) -> &mut Self {
        if self.document.get(GLOBAL_PARAMETERS).is_none() {
            self.document[GLOBAL_PARAMETERS] = json!([]);
        }
        self.document[GLOBAL_PARAMETERS]
            .as_array_mut()
            .expect("global parameters array")
            .extend(parameters);
        self
    }

    pub fn addSchema<T>(&mut self) -> &mut Self
    where
        T: ToSchema,
    {
        ensure_object_path(&mut self.document, &["components", "schemas"]);
        let schemas = self.document["components"]["schemas"]
            .as_object_mut()
            .expect("schemas must be an object");
        let mut factory = SchemaObjectFactory::new();
        factory.exploreModelSchema::<T>(schemas);
        self
    }

    pub fn addSchemaValue(&mut self, name: impl Into<String>, schema: Value) -> &mut Self {
        ensure_object_path(&mut self.document, &["components", "schemas"]);
        self.document["components"]["schemas"]
            .as_object_mut()
            .expect("schemas must be an object")
            .insert(name.into(), schema);
        self
    }

    pub fn build(&self) -> Value {
        self.document.clone()
    }
}

pub enum SecurityRequirementInput {
    Name(String),
    Object(Value),
}

impl From<&str> for SecurityRequirementInput {
    fn from(value: &str) -> Self {
        Self::Name(value.to_owned())
    }
}

impl From<String> for SecurityRequirementInput {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

impl From<Value> for SecurityRequirementInput {
    fn from(value: Value) -> Self {
        Self::Object(value)
    }
}

fn status_key(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn ensure_object_path(value: &mut Value, path: &[&str]) {
    let mut current = value;
    for key in path {
        if !current.get(*key).is_some_and(Value::is_object) {
            current[*key] = json!({});
        }
        current = &mut current[*key];
    }
}

fn merge_object(dest: &mut Value, source: Value) {
    if let (Some(dest), Some(source)) = (dest.as_object_mut(), source.as_object()) {
        for (key, value) in source {
            dest.insert(key.clone(), value.clone());
        }
    }
}
