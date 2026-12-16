'use strict';
require('reflect-metadata');
const { Module } = require('@nestjs/common');
const { NestFactory } = require('@nestjs/core');
const { SwaggerModule, DocumentBuilder } = require('@nestjs/swagger');
const { mkdtemp, writeFile, rm } = require('node:fs/promises');
const { tmpdir } = require('node:os');
const { join } = require('node:path');

class Root {}
Module({})(Root);
const probes = [
  { path: '/api/reference/docs?from=probe', markers: ['<title>Reference</title>', './docs/swagger-ui-init.js', "/extra.css", "/extra.js", 'window.demo=true;'] },
  { path: '/api/reference/docs/', markers: ['./swagger-ui-init.js'] },
  { path: '/api/reference/docs/index.html', markers: ['./swagger-ui-init.js'] },
  { path: '/api/reference/docs/unknown.js' },
  { path: '/api/reference/docs/swagger-ui-init.js', tenant: 'ui-a', markers: ['"x-tenant": "ui-a"', '"/external.json"', '"persistAuthorization": true'] },
  { path: '/api/reference/docs/docs/swagger-ui-init.js', tenant: 'ui-b', markers: ['"x-tenant": "ui-b"'] },
  { path: '/api/openapi.json', tenant: 'tenant-a', format: 'json' },
  { path: '/api/openapi.json', tenant: 'tenant-b', format: 'json' },
  { path: '/api/openapi.json', method: 'HEAD' },
  { path: '/openapi.json' },
  { path: '/api/reference/docs-yaml' },
  { path: '/headless' },
  { path: '/headless-json', format: 'json' },
  { path: '/schema.yml', markers: ['openapi: 3.0.0', 'title: Example'] },
  { path: '/off' },
  { path: '/off-json' },
  { path: '/ui-only-json' },
  { path: '/ui-only/swagger-ui-init.js', markers: ['"swaggerDoc"'] },
  { path: '/custom/swagger-ui.css', markers: ['/* custom asset */'] },
  { path: '/custom/LICENSE' },
  { path: '/custom/index.html', markers: ['./swagger-ui-init.js'] },
  { path: '/api/openapi.json', method: 'POST' },
];
(async () => {
  const app = await NestFactory.create(Root, { logger: false });
  const assets = await mkdtemp(join(tmpdir(), 'swagger-assets-'));
  const document = SwaggerModule.createDocument(app, new DocumentBuilder().setTitle('Example').setVersion('1').build());
  let factories = 0;
  let offFactories = 0;
  app.setGlobalPrefix('api');
  try {
    await writeFile(join(assets,'swagger-ui.css'), '/* custom asset */');
    await writeFile(join(assets,'LICENSE'), 'stock artifact');
    await writeFile(join(assets,'index.html'), 'stock index');
    SwaggerModule.setup('reference/docs', app, () => { factories++; return document; }, {
      ui: true, swaggerUiEnabled: false, useGlobalPrefix: true, raw: ['json'],
      jsonDocumentUrl: '/openapi.json', customSiteTitle: 'Reference',
      swaggerUrl: '/external.json', swaggerOptions: {persistAuthorization:true},
      customCssUrl: ['/extra.css'], customJs: ['/extra.js'], customJsStr: ['window.demo=true;'],
      patchDocumentOnRequest: async (req, res, value) => {
        await Promise.resolve();
        res.set('x-fixture', 'patched');
        return { ...value, 'x-tenant': req.headers['x-tenant'] || 'anon' };
      },
    });
    SwaggerModule.setup('headless', app, document, {
      swaggerUiEnabled: false, yamlDocumentUrl: '/schema.yml',
    });
    SwaggerModule.setup('off', app, () => { offFactories++; return document; }, {ui:false,raw:false});
    SwaggerModule.setup('ui-only', app, document, {raw:[]});
    SwaggerModule.setup('custom', app, document, {raw:false,customSwaggerUiPath:assets});
    const server = await app.listen(0, '127.0.0.1');
    const root = 'http://127.0.0.1:' + server.address().port;
    const cases = [];
    for (const probe of probes) {
      const res = await fetch(root + probe.path,{ method: probe.method || 'GET', headers: probe.tenant ? {'x-tenant':probe.tenant} : {} });
      const text = await res.text();
      const patched = res.headers.get('x-fixture');
      if (probe.markers) for (const marker of probe.markers) {
        if (!text.includes(marker)) throw new Error(probe.path + ' missing ' + marker);
      }
      cases.push({
        ...probe, status:res.status, contentType:res.headers.get('content-type')?.split(';')[0] ?? null,
        patched, factories, offFactories, ...(probe.format === 'json' ? {value:JSON.parse(text)} : {}),
        ...(probe.method === 'HEAD' ? {bodyLength:text.length} : {}),
      });
    }
    console.log(JSON.stringify({document,cases},null,2));
  } finally { await app.close(); await rm(assets,{recursive:true,force:true}); }
})().catch(error => { console.error(error);process.exitCode=1; });
