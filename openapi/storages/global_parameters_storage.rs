//! Port map for upstream `lib/storages/global-parameters.storage.ts`.
#![allow(non_snake_case, dead_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalParametersStorageHost {
    parameters: Vec<Value>,
}

impl GlobalParametersStorageHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, parameters: impl IntoIterator<Item = Value>) {
        self.parameters.extend(parameters);
    }

    pub fn getAll(&self) -> Vec<Value> {
        self.parameters.clone()
    }

    pub fn clear(&mut self) {
        self.parameters.clear();
    }
}
