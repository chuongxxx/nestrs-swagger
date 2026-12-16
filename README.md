# nestrs-swagger

Generate an OpenAPI document from Nest Rust routes.

[Framework and runnable HTTP example](https://github.com/nestrust/nestrs-nest/blob/main/packages/core/README.md)

Use Rust 1.90+. Keep the `swagger` dependency key so OpenAPI attributes can resolve their runtime.

```toml
[dependencies]
swagger = { package = "nestrs-swagger", version = "0.2.3" }
```

## Mount the docs

After creating your HTTP app and before listening, generate and mount its document:

```rust,ignore
use swagger::{DocumentBuilder, SwaggerModule};
let mut builder = DocumentBuilder::new();
builder.setTitle("Service API").setVersion("1.0");
let document = SwaggerModule::createDocument(&app, builder.build(), None).await?;
SwaggerModule::setup("/docs", &app, document)?;
```

Call `SwaggerModule::setup("/docs", &app, document)?` before starting the
HTTP server. Like NestJS, the mount serves Swagger UI at `/docs` and raw
OpenAPI at `/docs-json` and `/docs-yaml`. Consumers that previously fetched
JSON from the UI mount should switch to `/docs-json`. The UI bundles its
assets in debug and release builds; a copied executable can serve Swagger UI
without the original Cargo build directory or a CDN. Set
`default-features = false` to serve only the raw documents.

To use the fourth NestJS `setup` argument in Rust, call
`setupWithOptions` (Rust does not overload `setup`):

```rust,ignore
use swagger::{SwaggerModule, SwaggerRaw, SwaggerRawFormat, SwaggerSetupOptions};

SwaggerModule::setupWithOptions("/docs", &app, document, SwaggerSetupOptions {
    useGlobalPrefix: true,
    jsonDocumentUrl: Some("/openapi.json".into()),
    raw: SwaggerRaw::Only(vec![SwaggerRawFormat::Json]),
    customSiteTitle: Some("Service API".into()),
    ..Default::default()
})?;
```

UI and raw definitions are independent. `ui: Some(false)` hides the UI
without removing the raw documents, and `raw: SwaggerRaw::Disabled`
removes both raw formats without disabling the UI. A `SwaggerDocument::factory`
is evaluated lazily; an async `patchDocumentOnRequest` hook gets its own
copy and applies to JSON, YAML, and the UI init script. `swaggerOptions`
accepts JSON values, not JavaScript callbacks. Mount paths must be literal.
`customSwaggerUiPath` serves public assets from an explicitly trusted directory.

Swagger endpoints are middleware, outside the controller interceptor and
guard pipeline. To protect them, register authorization middleware before
`setup` or `setupWithOptions`, and cover the UI, assets, and raw URLs.

## Generate a document from a native application

`SwaggerModule::createDocument(&app, config, None).await?` scans discovered
Nest controllers. Its default operation IDs, controller tags, reflected named
scalar parameters and responses follow the checked NestJS Swagger 12.1.3
fixture. The previous `create_document(app, config, &metadata)` API remains
available for callers explicitly supplying operation metadata per route.

Rust does not reflect struct fields from a `TypeId`. Derive `ApiSchema` on a DTO
and register it once with `SwaggerDocumentOptions::addModel::<YourDto>()`.
Then pass `Some(options)` to `createDocument`. The scanner uses the registered
type automatically for matching request bodies and includes its schema in
`components.schemas`. An explicit response declaration can reference a registered
model by name, including array responses. With published Core/Macros, use typed
response metadata (equivalent to supplying metadata from the NestJS Swagger
compiler plugin):

```rust,ignore
let mut options = SwaggerDocumentOptions::default();
options.addResponseModel::<CatsController, CatDto>("create", false)
       .addResponseModel::<CatsController, CatDto>("list", true);
let document = SwaggerModule::createDocument(&app, config, Some(options)).await?;
```

For an application built with macros that expose the optional
`swagger-response-metadata` feature, set `options.inferResponseTypes = true`
and register DTOs with `addModel`. The scanner then uses their emitted return
types without per-handler registration, including `Json<T>`, `Vec<T>`, and
`Result<T, E>` wrapping known model or scalar types. This feature must be
enabled in the application's macros dependency; it is not available in macros
0.2.2. Explicit handler success responses retain precedence. Opaque return
types and unregistered structs are not inferred.

The scanner projects named wildcards, optional groups, and compound parameters
as NestJS does. This is an OpenAPI projection, not a change to the Rust
router: the documented template does not make a path parameter optional or
describe how many segments a wildcard matches. `swagger/apiWebhook` metadata
emits named webhooks in OpenAPI 3.1+, with a route-path fallback in 3.0.
For typed OpenAPI links, use `addLink::<ResponseDto, TargetController>`, or
`addPropertyLink::<ResponseDto, TargetDto>` with
`addDefaultGetter::<TargetDto, TargetController>`. These correspond to
NestJS's `ApiLink` and default-getter metadata. Use `linkNameFactory` to
customize generated names. An explicitly declared link with the same name wins.

Global parameters and responses added with `DocumentBuilder` are applied to
operations generated by either document entry point. Reusable components can still be
supplied separately under `components.parameters` or `components.responses`.

Document options include `ignoreGlobalPrefix`, `autoTagControllers`,
`operationIdFactory`, `onlyIncludeDecoratedEndpoints`, and module filters
(`includeModule` with optional `deepScanRoutes` for direct imports).
Explicit metadata works through core's `#[SetMetadata]` and `nativeMetadata`:
query/path/header parameter overrides, request/response schemas and media
types, security requirements, and vendor extensions. The standalone Swagger
controller-builder API is unchanged.

The differential tests cover HTTP setup behavior and generated OpenAPI.
To regenerate the fixtures in a checkout, install the pinned Node packages
into a temporary directory and run the real NestJS reference scripts:

```sh
deps="$(mktemp -d)"
npm install --prefix "$deps" --ignore-scripts @nestjs/swagger@12.1.3 @nestjs/common@12.6.3 \
  @nestjs/core@12.6.3 @nestjs/platform-express@12.6.3 reflect-metadata@0.2.2 rxjs@7.8.2
for fixture in document setup scanner include advanced; do
  NODE_PATH="$deps/node_modules" node "tests/fixtures/swagger-12.1.3/nestjs-$fixture.fixture.cjs" \
    > "tests/fixtures/swagger-12.1.3/$fixture.json"
done
```

Run `cargo test --locked` independently in this checkout; its framework
dependencies are fetched from crates.io, not sibling repositories.

## Publishing (maintainers)

The [release workflow](https://github.com/nestrust/nestrs-swagger/actions/workflows/release.yml)
tests pull requests and pushes to `main`. Only upstream `main` can publish.
In crates.io **Settings → Trusted Publishing** for
[nestrs-swagger](https://crates.io/crates/nestrs-swagger/settings),
register GitHub organization `nestrust`, repository `nestrs-swagger`, and workflow
file `release.yml`. Leave the GitHub environment blank. No long-lived token
is needed.

Bump the version in `Cargo.toml` for a release and update the lockfile when
it changes. Existing versions are skipped; a yanked version needs a new version.
If an upstream dependency release is pending, wait for its version on crates.io,
then rerun the workflow on `main` with **Run workflow**.
A passing pull request never publishes a crate.

### Schema derives without a direct Utoipa dependency

In each DTO module, import Utoipa from the same runtime crate as the derive:

```rust,ignore
use swagger::{ApiSchema, utoipa};

#[derive(ApiSchema)]
struct WidgetDto {
    label: String,
}
```

This example assumes the dependency is named `swagger` in your Cargo manifest.
Using the re-export provides the Utoipa module path generated by the derive
without adding a separate Utoipa dependency.
