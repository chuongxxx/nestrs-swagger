//! Native routing for NestJS Swagger's setup(), separate from document scanning.
#![allow(non_snake_case)]

use crate::openapi::swagger_ui::{serialize_document_json, serialize_document_yaml};
use nest_core::common::{HttpError, HttpRequest, HttpValue, Instance, ResponseRef};
use nest_core::NestApplication;
use once_cell::sync::OnceCell;
use serde_json::Value;
#[cfg(feature = "swagger-ui")]
use serde_json::json;
use std::{collections::BTreeMap, future::Future, path::PathBuf, pin::Pin, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwaggerRawFormat {
    Json,
    Yaml,
}

/// The three forms of NestJS Swagger's `raw` option.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SwaggerRaw {
    #[default]
    All,
    Disabled,
    Only(Vec<SwaggerRawFormat>),
}

impl SwaggerRaw {
    fn serves(&self, format: SwaggerRawFormat) -> bool {
        match self {
            Self::All => true,
            Self::Disabled => false,
            Self::Only(formats) => formats.contains(&format),
        }
    }
}

impl From<bool> for SwaggerRaw {
    fn from(value: bool) -> Self {
        if value { Self::All } else { Self::Disabled }
    }
}

pub type SwaggerDocumentFactory = Arc<dyn Fn() -> Result<Value, HttpError> + Send + Sync>;
pub type SwaggerDocumentPatch = Arc<
    dyn Fn(
            Arc<HttpRequest>,
            ResponseRef,
            Value,
        ) -> Pin<Box<dyn Future<Output = Result<Value, HttpError>> + Send>>
        + Send
        + Sync,
>;

/// A fixed OpenAPI document or a lazily evaluated, shared factory.
pub enum SwaggerDocument {
    Value(Value),
    Factory(SwaggerDocumentFactory),
}

impl SwaggerDocument {
    pub fn factory(make: impl Fn() -> Result<Value, HttpError> + Send + Sync + 'static) -> Self {
        Self::Factory(Arc::new(make))
    }
}

impl From<Value> for SwaggerDocument {
    fn from(document: Value) -> Self {
        Self::Value(document)
    }
}

#[derive(Clone, Default)]
pub struct SwaggerSetupOptions {
    pub useGlobalPrefix: bool,
    pub ui: Option<bool>,
    /// Legacy spelling; an explicit `ui` takes precedence.
    pub swaggerUiEnabled: Option<bool>,
    pub raw: SwaggerRaw,
    pub jsonDocumentUrl: Option<String>,
    pub yamlDocumentUrl: Option<String>,
    pub patchDocumentOnRequest: Option<SwaggerDocumentPatch>,
    pub swaggerUrl: Option<String>,
    pub swaggerOptions: Value,
    pub explorer: bool,
    pub customCss: Option<String>,
    pub customCssUrl: Vec<String>,
    pub customJs: Vec<String>,
    /// Trusted application JavaScript, not a request-supplied value.
    pub customJsStr: Vec<String>,
    pub customfavIcon: Option<String>,
    pub customSiteTitle: Option<String>,
    /// An explicit root containing publicly servable Swagger UI assets.
    pub customSwaggerUiPath: Option<PathBuf>,
}

#[cfg(feature = "swagger-ui")]
impl SwaggerSetupOptions {
    fn ui_options(&self) -> Value {
        let mut value = json!({
            "explorer": self.explorer,
            "swaggerOptions": if self.swaggerOptions.is_null() { json!({}) } else { self.swaggerOptions.clone() },
            "customCssUrl": self.customCssUrl,
            "customJs": self.customJs,
            "customJsStr": self.customJsStr,
        });
        for (name, option) in [
            ("swaggerUrl", &self.swaggerUrl),
            ("customCss", &self.customCss),
            ("customfavIcon", &self.customfavIcon),
            ("customSiteTitle", &self.customSiteTitle),
        ] {
            if let Some(text) = option {
                value[name] = json!(text);
            }
        }
        value
    }
}

#[derive(Clone, Copy)]
enum Format {
    Json,
    Yaml,
    #[cfg(feature = "swagger-ui")]
    InitJs,
}

impl Format {
    fn content_type(self) -> &'static str {
        match self {
            Self::Json => "application/json; charset=utf-8",
            Self::Yaml => "text/yaml; charset=utf-8",
            #[cfg(feature = "swagger-ui")]
            Self::InitJs => "application/javascript; charset=utf-8",
        }
    }
}

type Bytes = Arc<[u8]>;

#[derive(Clone)]
enum Endpoint {
    Document(Format),
    #[cfg(feature = "swagger-ui")]
    Static(&'static str, Bytes),
    #[cfg(feature = "swagger-ui")]
    NotFound,
}

struct Documents {
    source: SwaggerDocument,
    built: OnceCell<Value>,
    patch: Option<SwaggerDocumentPatch>,
    json: OnceCell<Bytes>,
    yaml: OnceCell<Bytes>,
    #[cfg(feature = "swagger-ui")]
    init: OnceCell<Bytes>,
    #[cfg(feature = "swagger-ui")]
    ui_options: Value,
}

impl Documents {
    fn document(&self) -> Result<&Value, HttpError> {
        match &self.source {
            SwaggerDocument::Value(value) => Ok(value),
            SwaggerDocument::Factory(make) => self.built.get_or_try_init(|| make()),
        }
    }

    fn encode(&self, format: Format, value: &Value) -> Result<Bytes, HttpError> {
        let data = match format {
            Format::Json => serialize_document_json(value),
            Format::Yaml => serialize_document_yaml(value)
                .map_err(|error| HttpError::Unknown(error.to_string()))?,
            #[cfg(feature = "swagger-ui")]
            Format::InitJs => {
                crate::openapi::swagger_ui::buildSwaggerInitJS(value, &self.ui_options)
            }
        };
        Ok(Arc::from(data.into_bytes()))
    }

    async fn response(
        &self,
        format: Format,
        request: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> Result<Bytes, HttpError> {
        let value = self.document()?;
        if let Some(patch) = &self.patch {
            // Each hook owns a copy. Concurrent requests and the base document
            // cannot observe another tenant's modifications.
            let patched = patch(request, response, value.clone()).await?;
            return self.encode(format, &patched);
        }
        let cache = match format {
            Format::Json => &self.json,
            Format::Yaml => &self.yaml,
            #[cfg(feature = "swagger-ui")]
            Format::InitJs => &self.init,
        };
        cache
            .get_or_try_init(|| self.encode(format, value))
            .cloned()
    }
}

fn literal_path(input: &str) -> Result<String, String> {
    let path = format!("/{}", input.trim_matches('/'));
    if !path
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'/' | b'-' | b'_' | b'.' | b'~'))
        || path.split('/').any(|part| matches!(part, "." | ".."))
        || path.contains("//")
    {
        return Err("Swagger endpoint must be a literal URL path".into());
    }
    Ok(path)
}

fn prefixed_path(prefix: &str, path: &str) -> String {
    format!("{prefix}{path}")
}

pub(crate) fn mount(
    path: &str,
    app: &NestApplication,
    document: SwaggerDocument,
    options: SwaggerSetupOptions,
) -> Result<(), String> {
    let prefix = if options.useGlobalPrefix {
        let path = literal_path(&app.getConfig().getGlobalPrefix())?;
        if path == "/" { String::new() } else { path }
    } else {
        String::new()
    };
    let mount = literal_path(&prefixed_path(&prefix, &literal_path(path)?))?;
    #[cfg(feature = "swagger-ui")]
    let serve_ui = options.ui.or(options.swaggerUiEnabled).unwrap_or(true);
    let mut endpoints = BTreeMap::new();

    #[cfg(feature = "swagger-ui")]
    let ui_assets = if serve_ui {
        Some(UiRoutes::register(&mount, &options, &mut endpoints)?)
    } else {
        None
    };

    for (raw, override_path, suffix, format) in [
        (
            SwaggerRawFormat::Json,
            &options.jsonDocumentUrl,
            "json",
            Format::Json,
        ),
        (
            SwaggerRawFormat::Yaml,
            &options.yamlDocumentUrl,
            "yaml",
            Format::Yaml,
        ),
    ] {
        if options.raw.serves(raw) {
            let path = match override_path.as_deref().filter(|p| !p.is_empty()) {
                Some(p) => literal_path(&prefixed_path(&prefix, &literal_path(p)?))?,
                None => format!("{mount}-{suffix}"),
            };
            endpoints
                .entry(path.clone())
                .or_insert(Endpoint::Document(format));
            endpoints
                .entry(format!("{path}/"))
                .or_insert(Endpoint::Document(format));
        }
    }

    #[cfg(feature = "swagger-ui")]
    if let Some(assets) = &ui_assets {
        assets.add_bundled(&mut endpoints)?;
    }

    if endpoints.is_empty() {
        return Ok(());
    }
    #[cfg(feature = "swagger-ui")]
    let ui_options = options.ui_options();
    let documents = Arc::new(Documents {
        source: document,
        built: OnceCell::new(),
        patch: options.patchDocumentOnRequest,
        json: OnceCell::new(),
        yaml: OnceCell::new(),
        #[cfg(feature = "swagger-ui")]
        init: OnceCell::new(),
        #[cfg(feature = "swagger-ui")]
        ui_options,
    });
    #[cfg(feature = "swagger-ui")]
    let custom_dirs = ui_assets
        .as_ref()
        .filter(|assets| assets.root.is_some())
        .map(|assets| assets.directories.clone())
        .unwrap_or_default();
    let adapter = app.getHttpAdapter();
    app.useMiddleware(vec![Arc::new(move |request, response, next| {
        if !matches!(request.method.as_str(), "GET" | "HEAD") {
            return next();
        }
        let path = request.path.split('?').next().unwrap_or_default();
        let endpoint = endpoints.get(path).cloned();
        #[cfg(feature = "swagger-ui")]
        let endpoint = endpoint.or_else(|| {
            custom_dirs
                .iter()
                .any(|dir| path.strip_prefix(dir).is_some_and(is_stock_document))
                .then_some(Endpoint::NotFound)
        });
        let Some(endpoint) = endpoint else {
            return next();
        };
        let head = request.method == "HEAD";
        let adapter = adapter.clone();
        let documents = documents.clone();
        Box::pin(async move {
            let bytes = match endpoint {
                Endpoint::Document(format) => {
                    adapter
                        .setHeader(&response, "content-type", format.content_type())
                        .map_err(HttpError::Unknown)?;
                    documents
                        .response(format, request, response.clone())
                        .await?
                }
                #[cfg(feature = "swagger-ui")]
                Endpoint::Static(content_type, bytes) => {
                    adapter
                        .setHeader(&response, "content-type", content_type)
                        .map_err(HttpError::Unknown)?;
                    bytes
                }
                #[cfg(feature = "swagger-ui")]
                Endpoint::NotFound => return Err(nest_core::common::NotFoundException::default().into()),
            };
            if adapter.isHeadersSent(&response) {
                return Ok(());
            }
            adapter
                .setHeader(&response, "content-length", &bytes.len().to_string())
                .map_err(HttpError::Unknown)?;
            let body = (!head).then(|| Arc::new(HttpValue::Bytes(bytes.to_vec())) as Instance);
            adapter
                .reply(&response, body, Some(200))
                .map_err(HttpError::Unknown)
        })
    })])?;

    #[cfg(feature = "swagger-ui")]
    if let Some(assets) = ui_assets {
        assets.mount_custom(app)?;
    }
    Ok(())
}

#[cfg(feature = "swagger-ui")]
struct UiRoutes {
    directories: Vec<String>,
    root: Option<PathBuf>,
}

#[cfg(feature = "swagger-ui")]
impl UiRoutes {
    fn register(
        mount: &str,
        options: &SwaggerSetupOptions,
        endpoints: &mut BTreeMap<String, Endpoint>,
    ) -> Result<Self, String> {
        use crate::openapi::swagger_ui::buildSwaggerHTML;

        const HTML: &str = "text/html; charset=utf-8";
        let directory = format!("{}/", mount.trim_end_matches('/'));
        let last = mount.rsplit('/').next().unwrap_or_default();
        let html_base = if last.is_empty() {
            "./".into()
        } else {
            format!("./{last}/")
        };
        let ui_options = options.ui_options();
        let render = |base| {
            Endpoint::Static(
                HTML,
                Arc::from(buildSwaggerHTML(base, &ui_options).into_bytes()),
            )
        };
        let root_html = render(&html_base);
        let folder_html = render("./");
        endpoints.insert(mount.into(), root_html);
        endpoints.insert(directory.clone(), folder_html.clone());
        endpoints.insert(format!("{directory}index.html"), folder_html);
        endpoints.insert(format!("{directory}LICENSE"), Endpoint::NotFound);
        endpoints.insert(
            format!("{directory}swagger-ui-init.js"),
            Endpoint::Document(Format::InitJs),
        );
        if !last.is_empty() {
            endpoints.insert(
                format!("{directory}{last}/swagger-ui-init.js"),
                Endpoint::Document(Format::InitJs),
            );
        }
        let mut directories = vec![directory.clone()];
        if !last.is_empty() && mount != format!("/{last}") {
            directories.push(format!("{directory}{last}/"));
        }
        let root = options
            .customSwaggerUiPath
            .as_ref()
            .map(|root| {
                let resolved = root
                    .canonicalize()
                    .map_err(|e| format!("Swagger assets directory: {e}"))?;
                if !resolved.is_dir() {
                    return Err("Swagger custom assets path must be a directory".to_owned());
                }
                Ok(resolved)
            })
            .transpose()?;
        Ok(Self { directories, root })
    }

    fn add_bundled(&self, endpoints: &mut BTreeMap<String, Endpoint>) -> Result<(), String> {
        if self.root.is_some() {
            return Ok(());
        }
        let config = Arc::new(utoipa_swagger_ui::Config::default());
        for (name, content_type) in [
            ("swagger-ui.css", "text/css"),
            ("swagger-ui-bundle.js", "text/javascript; charset=utf-8"),
            (
                "swagger-ui-standalone-preset.js",
                "text/javascript; charset=utf-8",
            ),
            ("favicon-16x16.png", "image/png"),
            ("favicon-32x32.png", "image/png"),
            ("oauth2-redirect.html", "text/html; charset=utf-8"),
        ] {
            let file = utoipa_swagger_ui::serve(name, config.clone())
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("Swagger UI asset missing: {name}"))?;
            let asset = Endpoint::Static(content_type, Arc::from(file.bytes.into_owned()));
            for directory in &self.directories {
                endpoints
                    .entry(format!("{directory}{name}"))
                    .or_insert_with(|| asset.clone());
            }
        }
        Ok(())
    }

    fn mount_custom(&self, app: &NestApplication) -> Result<(), String> {
        if let Some(root) = &self.root {
            for directory in &self.directories {
                app.useStaticAssets(
                    root,
                    nest_core::adapters::StaticAssetsOptions {
                        mountPath: directory.clone(),
                        indexFile: None,
                        ..Default::default()
                    },
                )?;
            }
        }
        Ok(())
    }
}

// The Core static handler already rejects disallowed path components. Guard
// the two ordinary stock document names before it serves the custom root.
#[cfg(feature = "swagger-ui")]
fn is_stock_document(path: &str) -> bool {
    fn decode(mut input: &[u8]) -> Option<Vec<u8>> {
        let mut bytes = Vec::with_capacity(input.len());
        while let Some((&first, rest)) = input.split_first() {
            if first == b'%' {
                let pair = rest.get(..2)?;
                let digits = std::str::from_utf8(pair).ok()?;
                bytes.push(u8::from_str_radix(digits, 16).ok()?);
                input = &rest[2..];
            } else {
                bytes.push(first);
                input = rest;
            }
        }
        Some(bytes)
    }
    decode(path.trim_end_matches('/').as_bytes()).is_some_and(|name| {
        name.eq_ignore_ascii_case(b"license") || name.eq_ignore_ascii_case(b"index.html")
    })
}
