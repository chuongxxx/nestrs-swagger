# nestrs-swagger

Generate an OpenAPI document from Nest Rust routes.

[Workspace and examples](../../README.md)

For the OpenAPI attribute macros, import the crate under the `swagger` dependency key.

```toml
swagger = { package = "nestrs-swagger", version = "0.2.1" }
```

## Mount the docs

Call `SwaggerModule::setup("/docs", &app, document)?` before starting the
HTTP server. Like NestJS, the mount serves Swagger UI at `/docs` and raw
OpenAPI at `/docs-json` and `/docs-yaml`. Consumers that previously fetched
JSON from the UI mount should switch to `/docs-json`. The UI bundles its
assets; it does not require a CDN. Set `default-features = false` to serve only
the raw documents.

The docs mount is independent of the API's global prefix. Use an explicitly
prefixed mount such as `/api/docs` if desired. Docs are served as middleware,
outside the controller interceptor and guard pipeline. To restrict access,
register authorization middleware before mounting the docs, and protect the
UI, assets, and both raw-document URLs.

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
`components.schemas`. It does not infer schemas from arbitrary return types.

The native options in this change are `ignoreGlobalPrefix`,
`autoTagControllers` and `operationIdFactory`, plus the model registry.
For explicit operation metadata, use the core `#[SetMetadata]` attribute with
the Swagger metadata key and `nativeMetadata` to convert a JSON value. Examples
of operation and exclusion metadata are in `tests/native_document_parity.rs`.
The standalone Swagger controller-builder API is unchanged.

The fixture compares both `paths` and `components` against output from a real
NestJS process. To reproduce the reference, copy
`tests/fixtures/swagger-12.1.3/nestjs-document.fixture.cjs` to a temporary
Node workspace, then run:

```sh
npm install --ignore-scripts @nestjs/swagger@12.1.3 @nestjs/common@12.6.3 \
  @nestjs/core@12.6.3 @nestjs/platform-express@12.6.3 reflect-metadata@0.2.2 rxjs@7.8.2
node nestjs-document.fixture.cjs > document.json
```

Run `cargo test --locked` independently in this checkout; its framework
dependencies are fetched from crates.io, not sibling repositories.
