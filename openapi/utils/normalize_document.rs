//! Final OpenAPI version normalization shared by both document entry points.
use serde_json::{Value, json};
use std::collections::HashSet;

pub(crate) fn convert_nullable_to_oas31(value: &mut Value) {
    let map = match value {
        Value::Array(values) => {
            values.iter_mut().for_each(convert_nullable_to_oas31);
            return;
        }
        Value::Object(map) => map,
        _ => return,
    };
    for (name, value) in map.iter_mut() {
        if name.starts_with("x-")
            || matches!(
                name.as_str(),
                "example" | "examples" | "default" | "const" | "enum"
            )
        {
            continue;
        }
        match value.as_object_mut().filter(|_| {
            matches!(
                name.as_str(),
                "properties"
                    | "patternProperties"
                    | "$defs"
                    | "schemas"
                    | "headers"
                    | "responses"
                    | "requestBodies"
                    | "parameters"
                    | "callbacks"
                    | "pathItems"
                    | "webhooks"
                    | "encoding"
            )
        }) {
            Some(entries) => {
                for (key, entry) in entries {
                    if name != "responses" || !key.starts_with("x-") {
                        convert_nullable_to_oas31(entry);
                    }
                }
            }
            None => convert_nullable_to_oas31(value),
        }
    }
    if map.get("nullable").is_some_and(Value::is_boolean)
        && map.shift_remove("nullable") == Some(json!(true))
    {
        let combinator = ["allOf", "oneOf", "anyOf"]
            .into_iter()
            .find(|key| map.get(*key).is_some_and(Value::is_array));
        let reference = map.shift_remove("$ref");
        if reference.is_some() || combinator.is_some() {
            let mut inner = serde_json::Map::new();
            if let Some(reference) = reference {
                inner.insert("$ref".into(), reference);
            }
            if let Some(key) = combinator {
                let mut items = map.shift_remove(key).expect("checked array");
                if map.get("type").is_some_and(|value| value == "object")
                    && !map.contains_key("properties")
                {
                    map.shift_remove("type");
                }
                let array = items.as_array_mut().expect("checked array");
                if inner.is_empty() && key == "allOf" && array.len() == 1 {
                    if let Value::Object(single) = array[0].take() {
                        inner.extend(single);
                    }
                } else {
                    inner.insert(key.into(), items);
                }
            }
            map.insert("anyOf".into(), json!([inner, {"type":"null"}]));
        } else {
            if let Some(kind) = map.get_mut("type") {
                let mut types = match kind.take() {
                    Value::Array(types) => types,
                    ty => vec![ty],
                };
                if !types.iter().any(|kind| kind == "null") {
                    types.push(json!("null"));
                }
                *kind = Value::Array(types);
            }
            if let Some(values) = map.get_mut("enum").and_then(Value::as_array_mut)
                && !values.contains(&Value::Null)
            {
                values.push(Value::Null);
            }
        }
    }
    for (exclusive, bound) in [
        ("exclusiveMinimum", "minimum"),
        ("exclusiveMaximum", "maximum"),
    ] {
        if let Some(flag) = map.get(exclusive).and_then(Value::as_bool) {
            map.shift_remove(exclusive);
            if flag && map.get(bound).is_some_and(Value::is_number) {
                let value = map.shift_remove(bound).expect("checked bound");
                map.insert(exclusive.into(), value);
            }
        }
    }
}

fn for_each_operation(document: &mut Value, mut visit: impl FnMut(&mut Value)) {
    for key in ["paths", "webhooks"] {
        let Some(paths) = document.get_mut(key).and_then(Value::as_object_mut) else {
            continue;
        };
        for item in paths.values_mut().filter_map(Value::as_object_mut) {
            for (field, value) in item {
                if field == "additionalOperations" {
                    if let Some(extra) = value.as_object_mut() {
                        extra.values_mut().for_each(&mut visit);
                    }
                } else if value.get("responses").is_some() {
                    visit(value);
                }
            }
        }
    }
}

pub(crate) fn remove_dangling_links(document: &mut Value) {
    let mut ids = HashSet::new();
    for_each_operation(document, |operation| {
        if let Some(id) = operation["operationId"].as_str() {
            ids.insert(id.to_owned());
        }
    });
    for_each_operation(document, |operation| {
        let Some(responses) = operation
            .get_mut("responses")
            .and_then(Value::as_object_mut)
        else {
            return;
        };
        for response in responses.values_mut().filter_map(Value::as_object_mut) {
            if let Some(links) = response.get_mut("links").and_then(Value::as_object_mut) {
                links.retain(|_, link| {
                    link["operationId"]
                        .as_str()
                        .is_none_or(|id| id.is_empty() || ids.contains(id))
                });
                if links.is_empty() {
                    response.shift_remove("links");
                }
            }
        }
    });
}
