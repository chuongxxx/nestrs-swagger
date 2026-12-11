//! Port map for upstream `lib/services/swagger-types-mapper.ts`.
#![allow(non_snake_case, dead_code)]
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwaggerTypesMapper {
    pub metadata: Value,
}
impl SwaggerTypesMapper {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn mapParamTypes(&self, parameters: impl IntoIterator<Item = Value>) -> Value {
        Value::Array(
            parameters
                .into_iter()
                .map(|param| self.map_param_type(param))
                .collect(),
        )
    }

    pub fn mapTypeToOpenAPIType(&self, type_name: &str) -> String {
        let mut chars = type_name.chars();
        match chars.next() {
            Some(first) => first.to_lowercase().chain(chars).collect(),
            None => String::new(),
        }
    }

    pub fn getSchemaOptions(&self, param: &Value) -> Value {
        let mut options = Map::new();
        if let Some(param) = param.as_object() {
            for key in self.getSchemaOptionsKeys() {
                if let Some(value) = param.get(key).filter(|value| !value.is_null()) {
                    options.insert(key.to_string(), value.clone());
                }
            }
        }
        Value::Object(options)
    }

    pub fn getSchemaOptionsKeys(&self) -> Vec<&'static str> {
        vec![
            "properties",
            "patternProperties",
            "additionalProperties",
            "minimum",
            "maximum",
            "maxProperties",
            "minItems",
            "minProperties",
            "maxItems",
            "minLength",
            "maxLength",
            "exclusiveMaximum",
            "exclusiveMinimum",
            "uniqueItems",
            "multipleOf",
            "title",
            "format",
            "pattern",
            "nullable",
            "default",
            "example",
            "oneOf",
            "anyOf",
            "type",
            "items",
        ]
    }

    pub fn hasRawContentDefinition(&self, param: &Value) -> bool {
        param.get("content").is_some()
    }

    pub fn hasSchemaDefinition(&self, param: &Value) -> bool {
        param.get("schema").is_some()
    }

    pub fn isEnumArrayType(&self, param: &Value) -> bool {
        param
            .get("isArray")
            .and_then(Value::as_bool)
            .unwrap_or(false)
            && param.pointer("/items/enum").is_some()
    }

    pub fn omitParamKeys(&self, param: &Value) -> Value {
        let mut output = param.as_object().cloned().unwrap_or_default();
        for key in self.keys_to_remove() {
            output.remove(key);
        }
        Value::Object(output)
    }

    fn map_param_type(&self, param: Value) -> Value {
        if self.hasSchemaDefinition(&param) || self.hasRawContentDefinition(&param) {
            let mut param_object = param.as_object().cloned().unwrap_or_default();
            if let Some(schema) = param_object
                .get_mut("schema")
                .and_then(Value::as_object_mut)
            {
                if let Some(value) = schema.remove("type") {
                    schema.insert(
                        "type".to_string(),
                        value
                            .as_str()
                            .map(|value| json!(self.mapTypeToOpenAPIType(value)))
                            .unwrap_or(value),
                    );
                }
            }
            return self.omitParamKeys(&Value::Object(param_object));
        }

        let mut param_object = param.as_object().cloned().unwrap_or_default();
        let type_name = param_object
            .get("type")
            .and_then(Value::as_str)
            .map(|value| self.mapTypeToOpenAPIType(value));
        if let Some(type_name) = type_name {
            param_object.insert("type".to_string(), json!(type_name));
        }
        let param = Value::Object(param_object.clone());

        if self.isEnumArrayType(&param)
            || param
                .get("isArray")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        {
            let mut output = self
                .omitParamKeys(&param)
                .as_object()
                .cloned()
                .unwrap_or_default();
            output.insert(
                "schema".to_string(),
                json!({
                    "type": "array",
                    "items": param.get("items").cloned().unwrap_or_else(|| {
                        json!({ "type": param.get("type").cloned().unwrap_or_else(|| json!("string")) })
                    })
                }),
            );
            return Value::Object(output);
        }

        let mut output = self
            .omitParamKeys(&param)
            .as_object()
            .cloned()
            .unwrap_or_default();
        let mut schema = self
            .getSchemaOptions(&param)
            .as_object()
            .cloned()
            .unwrap_or_default();
        if let Some(value) = param.get("enum").filter(|value| !value.is_null()) {
            schema.insert("enum".to_string(), value.clone());
        }
        if let Some(value) = param.get("type").filter(|value| !value.is_null()) {
            schema.insert("type".to_string(), value.clone());
        }
        if let Some(value) = param.get("$ref").filter(|value| !value.is_null()) {
            schema.insert("$ref".to_string(), value.clone());
        }
        output.insert("schema".to_string(), Value::Object(schema));
        Value::Object(output)
    }

    fn keys_to_remove(&self) -> Vec<&'static str> {
        let mut keys = vec![
            "isArray",
            "enum",
            "enumName",
            "enumSchema",
            "$ref",
            "selfRequired",
        ];
        keys.extend(self.getSchemaOptionsKeys());
        keys
    }
}
