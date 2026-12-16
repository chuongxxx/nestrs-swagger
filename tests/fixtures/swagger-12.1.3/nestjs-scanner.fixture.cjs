'use strict';
require('reflect-metadata');
const { Controller, Get, Post, Query, Param, Module, VersioningType } = require('@nestjs/common');
const { NestFactory } = require('@nestjs/core');
const {
  ApiBearerAuth, ApiBody, ApiConsumes, ApiExtension, ApiHeader, ApiIncludeEndpoint,
  ApiOperation, ApiProduces, ApiProperty, ApiQuery, ApiResponse, ApiSecurity, ApiTags, SwaggerModule,
  DocumentBuilder,
} = require('@nestjs/swagger');

class CatalogItemDto {}
ApiProperty({type:String})(CatalogItemDto.prototype,'title');

class CatalogController {
  find(id, q) {}
  upload() {}
  items() {}
}
Controller({ path: 'catalog', version: ['1', '2'] })(CatalogController);
ApiTags('catalog')(CatalogController);
ApiBearerAuth('bearer')(CatalogController);
ApiHeader({name:'X-Tenant',required:false,description:'Tenant'})(CatalogController);
ApiExtension('x-source','catalog')(CatalogController);
const proto = CatalogController.prototype;
function dec(name, decorator) {
  decorator(proto, name, Object.getOwnPropertyDescriptor(proto, name));
}
dec('find',Get(['alpha/:id','beta/:id']));
Reflect.defineMetadata('design:paramtypes',[Number,String],proto,'find');
Param('id')(proto,'find',0);
Query('q')(proto,'find',1);
dec('find',ApiIncludeEndpoint());
dec('find',ApiTags('lookup'));
dec('find',ApiSecurity('workspace',['catalog:read']));
dec('find',ApiOperation({summary:'Find item'}));
dec('find',ApiHeader({ name:'X-Client', required:true }));
dec('find',ApiQuery({ name:'q', required:false, description:'Search term', schema:{type:'string',minLength:2} }));
dec('find',ApiExtension('x-source','lookup'));
dec('find',ApiProduces('application/vnd.fixture+json','application/json'));
dec('find',ApiResponse({ status:200,description:'Found',schema:{type:'string'} }));
dec('items',Get('items'));
dec('items',ApiResponse({status:200,description:'Items',type:[CatalogItemDto]}));
dec('upload',Post('upload'));
dec('upload',ApiConsumes('application/xml','application/json'));
dec('upload',ApiBody({required:false,description:'Item data',schema:{type:'object',properties:{title:{type:'string'}}}}));
class Root {}
Module({ controllers:[CatalogController] })(Root);
(async () => {
  const app = await NestFactory.create(Root,{logger:false});
  try {
    app.setGlobalPrefix('api');
    app.enableVersioning({type:VersioningType.URI,prefix:'rev'});
    const config = new DocumentBuilder().setTitle('Catalog').setVersion('1').build();
    const defaults = SwaggerModule.createDocument(app,config);
    const filtered = SwaggerModule.createDocument(app,config,{onlyIncludeDecoratedEndpoints:true});
    console.log(JSON.stringify({defaults:defaults.paths,filtered:filtered.paths,schemas:defaults.components.schemas},null,2));
  } finally { await app.close(); }
})().catch(e=>{console.error(e);process.exitCode=1;});
