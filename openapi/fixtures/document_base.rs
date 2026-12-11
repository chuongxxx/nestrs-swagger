//! Port map for upstream `lib/fixtures/document.base.ts`.
#![allow(non_snake_case)]

use serde_json::{Value, json};

pub fn build_document_base() -> Value {
    json!({
        "openapi": "3.0.0",
        "info": {
            "title": "",
            "description": "",
            "version": "1.0.0",
            "contact": {}
        },
        "tags": [],
        "servers": [],
        "components": {}
    })
}

pub fn buildDocumentBase() -> Value {
    build_document_base()
}
