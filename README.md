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
