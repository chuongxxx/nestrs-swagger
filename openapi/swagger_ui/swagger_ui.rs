//! Swagger UI builders ported from upstream `lib/swagger-ui/swagger-ui.ts`.
#![allow(non_snake_case, dead_code)]

use std::path::PathBuf;

use serde_json::{Map, Number, Value, json};
use yaml_rust2::{Yaml, YamlEmitter, yaml::Hash};

use super::constants::{favIconHtml, htmlTemplateString, jsTemplateString};
use super::helpers::buildJSInitOptions;

pub fn buildSwaggerInitJS(swagger_doc: &Value, custom_options: &Value) -> String {
    let swagger_options = custom_options
        .get("swaggerOptions")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let swagger_url = custom_options.get("swaggerUrl").cloned();

    let mut init_options = Map::new();
    init_options.insert("swaggerDoc".to_string(), swagger_doc.clone());
    if let Some(swagger_url) = swagger_url {
        init_options.insert("swaggerUrl".to_string(), swagger_url);
    }
    init_options.insert("customOptions".to_string(), swagger_options);

    jsTemplateString().replace(
        "<% swaggerOptions %>",
        &buildJSInitOptions(&Value::Object(init_options)),
    )
}

pub fn buildSwaggerInitJSDefault(swagger_doc: &Value) -> String {
    buildSwaggerInitJS(swagger_doc, &json!({}))
}

pub fn getSwaggerAssetsAbsoluteFSPath() -> Option<PathBuf> {
    std::env::var_os("SWAGGER_UI_DIST_PATH").map(PathBuf::from)
}

fn to_external_script_tag(url: &str) -> String {
    format!("<script src='{url}'></script>")
}

fn to_inline_script_tag(js_code: &str) -> String {
    format!("<script>{js_code}</script>")
}

fn to_external_stylesheet_tag(url: &str) -> String {
    format!("<link href='{url}' rel='stylesheet'>")
}

fn value_as_string(value: &Value) -> Option<String> {
    value.as_str().map(ToOwned::to_owned)
}

fn to_tags(custom_code: Option<&Value>, to_tag: fn(&str) -> String) -> String {
    match custom_code {
        None | Some(Value::Null) | Some(Value::Bool(false)) => String::new(),
        Some(Value::String(code)) => to_tag(code),
        Some(Value::Array(codes)) => codes
            .iter()
            .filter_map(value_as_string)
            .map(|code| to_tag(&code))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

pub fn buildSwaggerHTML(base_url: &str, custom_options: &Value) -> String {
    let custom_css = custom_options
        .get("customCss")
        .and_then(Value::as_str)
        .unwrap_or("");
    let custom_fav_icon = custom_options.get("customfavIcon");
    let custom_site_title = custom_options
        .get("customSiteTitle")
        .and_then(Value::as_str)
        .unwrap_or("Swagger UI");
    let explorer = custom_options
        .get("explorer")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let fav_icon_string = match custom_fav_icon {
        Some(Value::String(icon)) if !icon.is_empty() => {
            format!("<link rel='icon' href='{icon}' />")
        }
        _ => favIconHtml().to_string(),
    };
    let explorer_css = if explorer {
        ""
    } else {
        ".swagger-ui .topbar .download-url-wrapper { display: none }"
    };

    htmlTemplateString()
        .replace("<% customCss %>", custom_css)
        .replace("<% explorerCss %>", explorer_css)
        .replace("<% favIconString %>", &fav_icon_string)
        .replace("<% baseUrl %>", base_url)
        .replace(
            "<% customJs %>",
            &to_tags(custom_options.get("customJs"), to_external_script_tag),
        )
        .replace(
            "<% customJsStr %>",
            &to_tags(custom_options.get("customJsStr"), to_inline_script_tag),
        )
        .replace(
            "<% customCssUrl %>",
            &to_tags(
                custom_options.get("customCssUrl"),
                to_external_stylesheet_tag,
            ),
        )
        .replace("<% title %>", custom_site_title)
}

pub fn buildSwaggerHTMLDefault(base_url: &str) -> String {
    buildSwaggerHTML(base_url, &json!({}))
}

pub fn serialize_document_json(document: &Value) -> String {
    serde_json::to_string(document).expect("serde_json::Value should always serialize")
}

pub fn serialize_document_yaml(document: &Value) -> Result<String, yaml_rust2::EmitError> {
    let yaml = value_to_yaml(document);
    let mut output = String::new();
    {
        let mut emitter = YamlEmitter::new(&mut output);
        emitter.dump(&yaml)?;
    }
    Ok(output)
}

fn value_to_yaml(value: &Value) -> Yaml {
    match value {
        Value::Null => Yaml::Null,
        Value::Bool(value) => Yaml::Boolean(*value),
        Value::Number(number) => number_to_yaml(number),
        Value::String(value) => Yaml::String(value.clone()),
        Value::Array(values) => Yaml::Array(values.iter().map(value_to_yaml).collect()),
        Value::Object(values) => {
            let mut hash = Hash::new();
            for (key, value) in values {
                hash.insert(Yaml::String(key.clone()), value_to_yaml(value));
            }
            Yaml::Hash(hash)
        }
    }
}

fn number_to_yaml(number: &Number) -> Yaml {
    if let Some(value) = number.as_i64() {
        Yaml::Integer(value)
    } else if let Some(value) = number.as_u64().and_then(|value| i64::try_from(value).ok()) {
        Yaml::Integer(value)
    } else {
        Yaml::Real(number.to_string())
    }
}
