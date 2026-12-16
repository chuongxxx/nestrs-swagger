require('reflect-metadata');
const { Body, Controller, Get, HttpCode, Module, Param, Post, Query } = require('@nestjs/common');
const { NestFactory } = require('@nestjs/core');
const { ApiExcludeEndpoint, ApiOperation, ApiProperty, DocumentBuilder, SwaggerModule } = require('@nestjs/swagger');

class CreateCatDto {}
ApiProperty({type: String})(CreateCatDto.prototype, 'name');

class CatsController {
  find(id, q) { return {id, q}; }
  create(dto) { return dto; }
  hidden() {}
}
Controller('cats')(CatsController);
const proto = CatsController.prototype;
const method = (key, decorator) => decorator(proto, key, Object.getOwnPropertyDescriptor(proto, key));
Reflect.defineMetadata('design:paramtypes', [Number, String], proto, 'find');
Param('id')(proto, 'find', 0);
Query('q')(proto, 'find', 1);
method('find', Get(':id'));
method('find', HttpCode(202));
method('find', ApiOperation({summary:'Find a cat'}));
Reflect.defineMetadata('design:paramtypes', [CreateCatDto], proto, 'create');
Body()(proto, 'create', 0);
method('create', Post());
method('hidden', Get('hidden'));
method('hidden', ApiExcludeEndpoint());

class Root {}
Module({controllers:[CatsController]})(Root);

async function main() {
  const app = await NestFactory.create(Root, {logger:false});
  app.setGlobalPrefix('api');
  await app.init();
  const config = new DocumentBuilder().setTitle('Cats').setVersion('1').build();
  const build = opts => {
    const {paths, components} = SwaggerModule.createDocument(app, config, opts);
    return {paths, components};
  };
  console.log(JSON.stringify({
    defaults: build({}),
    customized: build({
      ignoreGlobalPrefix:true, autoTagControllers:false,
      operationIdFactory: (controller, method) => controller + '.' + method,
    }),
  }, null, 2));
  await app.close();
}
main().catch(error => { console.error(error); process.exitCode = 1; });
