//! Port map for upstream `lib/services/parameter-metadata-accessor.ts`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
)]
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub type ParamWithTypeMetadata = Value;
pub type ParamsWithType = Value;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParameterMetadataAccessor {
    pub metadata: Value,
}
impl ParameterMetadataAccessor {
    pub fn new() -> Self {
        Self {
            metadata: json!({}),
        }
    }
    pub fn explore(&self, types: &[Value], route_args_metadata: &Value) -> Option<Value> {
        if types.is_empty() {
            return None;
        }
        let mut parameters = Map::new();
        let Value::Object(route_args) = route_args_metadata else {
            return None;
        };

        for (key, param) in route_args {
            let index = param.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let location = self.mapParamType(key);
            let name = param.get("data").cloned();
            if location == "placeholder"
                || (location == "body" && name.as_ref().is_some_and(|v| !v.is_null()))
            {
                continue;
            }

            let mut item = Map::new();
            if let Some(param_type) = types.get(index) {
                item.insert("type".to_string(), param_type.clone());
            }
            if let Some(name) = name {
                item.insert("name".to_string(), name);
            }
            item.insert("required".to_string(), Value::Bool(true));
            item.insert("in".to_string(), Value::String(location));
            parameters.insert(key.clone(), Value::Object(item));
        }

        (!parameters.is_empty()).then_some(Value::Object(parameters))
    }

    pub fn mapParamType(&self, key: &str) -> String {
        match key
            .split(':')
            .next()
            .and_then(|value| value.parse::<u8>().ok())
        {
            // Nest RouteParamtypes enum values: REQUEST=0, RESPONSE=1, NEXT=2,
            // BODY=3, QUERY=4, PARAM=5, HEADERS=6.
            Some(3) => "body",
            Some(4) => "query",
            Some(5) => "path",
            Some(6) => "header",
            _ => "placeholder",
        }
        .to_string()
    }
}
