'use strict';
require('reflect-metadata');
const {Controller, Get, Module} = require('@nestjs/common');
const {NestFactory} = require('@nestjs/core');
const {SwaggerModule, DocumentBuilder} = require('@nestjs/swagger');
class BranchController { list() {} }
class OtherController { list() {} }
class LeafController { list() {} }
for (const [path, C] of [['branches',BranchController],['other',OtherController],['leaf',LeafController]]) {
  Controller(path)(C);
  Get()(C.prototype,'list',Object.getOwnPropertyDescriptor(C.prototype,'list'));
}
class LeafModule {}
Module({controllers:[LeafController]})(LeafModule);
class BranchModule {}
Module({imports:[LeafModule],controllers:[BranchController]})(BranchModule);
class IncludeModule {}
Module({imports:[BranchModule],controllers:[OtherController]})(IncludeModule);
(async () => {
  const app = await NestFactory.create(IncludeModule, {logger:false});
  try {
    const config = new DocumentBuilder().build();
    const include = [IncludeModule];
    const shallow = SwaggerModule.createDocument(app,config,{include});
    const deep = SwaggerModule.createDocument(app,config,{include,deepScanRoutes:true});
    console.log(JSON.stringify({shallow:shallow.paths,deep:deep.paths},null,2));
  } finally { await app.close(); }
})().catch(error=>{console.error(error);process.exitCode=1;});
