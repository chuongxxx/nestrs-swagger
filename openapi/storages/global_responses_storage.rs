//! Port map for upstream `lib/storages/global-responses.storage.ts`.
#![allow(non_snake_case, dead_code)]
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalResponsesStorageHost {
    responses: Map<String, Value>,
}

impl GlobalResponsesStorageHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, responses: Value) {
        if let Value::Object(responses) = responses {
            self.responses.extend(responses);
        }
    }

    pub fn getAll(&self) -> Value {
        Value::Object(self.responses.clone())
    }

    pub fn clear(&mut self) {
        self.responses.clear();
    }
}
