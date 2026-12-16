'use strict';
require('reflect-metadata');
const {All, Controller, Get, Post, HttpCode, Module, Param} = require('@nestjs/common');
const {NestFactory} = require('@nestjs/core');
const {
  ApiProperty, ApiProduces, ApiResponse, ApiWebhook, ApiLink, ApiDefaultGetter, ApiOperation, DocumentBuilder, SwaggerModule,
} = require('@nestjs/swagger');

class ReceiptDto {}
ApiProperty({type:String,link:()=>ReceiptDto})(ReceiptDto.prototype,'id');

// Metadata as emitted by the official Swagger TypeScript plugin for these
// return types. Supplying the factory directly keeps the fixture compiler-free.
class AdvancedController {
  static _OPENAPI_METADATA_FACTORY() {
    return {
      create: {status:202,type:ReceiptDto},
      list: {status:200,type:[ReceiptDto]},
      explicit: {status:200,type:ReceiptDto},
    };
  }
  file() {}
  archive() {}
  assets() {}
  legacy() {}
  shortcuts() {}
  create() {}
  list() {}
  explicit() {}
  receipt() {}
  event() {}
  plain() {}
  lookup() {}
  related() {}
  all() {}
}
class OtherController { event() {} }
Controller('advanced')(AdvancedController);
Controller('other')(OtherController);
const method = (C,key,...decorators) => {
  for (const dec of decorators) dec(C.prototype,key,Object.getOwnPropertyDescriptor(C.prototype,key));
};
ApiResponse({status:503,description:'Unavailable',type:String})(AdvancedController);
ApiProduces('application/json')(AdvancedController);
method(AdvancedController,'file', Get('file/:id.:ext'));
Param('id')(AdvancedController.prototype,'file',0);
Param('ext')(AdvancedController.prototype,'file',1);
Reflect.defineMetadata('design:paramtypes',[String,String],AdvancedController.prototype,'file');
method(AdvancedController,'archive', Get('archive{/:year}'));
method(AdvancedController,'assets', Get('assets/*parts'));
method(AdvancedController,'legacy', Get('legacy/*'));
method(AdvancedController,'shortcuts', Get('shortcuts/*/end'));
method(AdvancedController,'create', Post('receipts'), HttpCode(202),
  ApiProduces('application/vnd.receipt+json'), ApiResponse({status:400,description:'Invalid'}));
method(AdvancedController,'list', Get('receipts'));
method(AdvancedController,'explicit', Get('explicit'), ApiResponse({status:204,description:'No content'}));
method(AdvancedController,'receipt', Post('receipt'), ApiWebhook('receiptCreated'));
method(AdvancedController,'event', Post('event'), ApiWebhook());
method(OtherController,'event', Post('event'), ApiWebhook());
method(AdvancedController,'plain', Get('plain'), ApiResponse({
  status:200, description:'', links:{
    receipt:{operationId:'AdvancedController_create'},
    dead:{operationId:'NoSuchMethod'},
    external:{operationRef:'./other.yaml#/paths/~1other/get'},
  },
}));
method(AdvancedController,'lookup', Get('lookup/:id'), ApiOperation({operationId:'readReceipt'}),
  ApiLink({from:ReceiptDto,routeParam:'id'}));
method(AdvancedController,'related', Get('related/:id'), ApiDefaultGetter(ReceiptDto,'id'));
method(AdvancedController,'all', All('all'));

class Root {}
Module({controllers:[AdvancedController,OtherController]})(Root);
(async () => {
  const app = await NestFactory.create(Root,{logger:false});
  try {
    await app.init();
    function config(version) {
      const builder = new DocumentBuilder();
      builder.setOpenAPIVersion(version)
        .addGlobalParameters({in:'header',name:'X-Trace',schema:{type:'string'},required:false})
        .addGlobalResponse(
          {status:429,description:'Rate limit'},
          {status:503,description:'Global fallback'},
        );
      const document = builder.build();
      document.components.schemas = {
        Constraints: {
          type:'object',
          properties:{
            example:{type:'string',nullable:true},
            'x-field':{type:'number',minimum:0,exclusiveMinimum:true},
            ref:{allOf:[{$ref:'#/components/schemas/ReceiptDto'}],nullable:true},
            kind:{type:'string',enum:['ok'],nullable:true},
          },
          example:{type:'string',nullable:true},
          'x-note':{type:'string',nullable:true},
        },
      };
      return document;
    }
    const v31 = SwaggerModule.createDocument(app,config('3.1.0'));
    const v30 = SwaggerModule.createDocument(app,config('3.0.0'));
    const v32 = SwaggerModule.createDocument(app,config('3.2.0'));
    const legacyWebhooks = Object.fromEntries(Object.entries(v30.paths)
      .filter(([path]) => !(path in v31.paths)));
    const {query, additionalOperations} = v32.paths['/advanced/all'];
    console.log(JSON.stringify({
      paths:v31.paths, webhooks:v31.webhooks, schemas:v31.components.schemas,
      legacyWebhooks, legacySchema:v30.components.schemas.Constraints, all32:{query,additionalOperations},
      globalComponents: [v31.components.parameters ?? null, v31.components.responses ?? null],
    },null,2));
  } finally { await app.close(); }
})().catch(error=>{console.error(error);process.exitCode=1;});
