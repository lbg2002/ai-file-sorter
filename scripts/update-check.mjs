import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import vm from "node:vm";
const code=readFileSync("web/app.js","utf8").split("init();").shift();
for(const choice of ["later","install","error","none"]){
 const calls=[],elements={};
 const getElementById=id=>elements[id]??={style:{},focus(){},showModal(){this.open=true},close(){this.open=false},addEventListener(type,cb){
  assert.equal(type,"close");
  assert.match(elements["update-title"].textContent,/v0.2.0 → v0.3.0/);
  assert.equal(elements["update-notes"].textContent,"<test>");
  this.returnValue=choice==="later"?"later":"install";this.close();cb();
 }};
 const invoke=async (cmd,args)=>{
  calls.push(cmd);
  if(cmd==="check_update")return choice==="none"?null:{current:"0.2.0",version:"0.3.0",notes:"<test>",digest:"abc"};
  assert.equal(args.version,"0.3.0");assert.equal(args.digest,"abc");
  if(choice==="error")throw Error("校验失败");
 };
 const context={window:{__TAURI__:{core:{invoke}}},document:{getElementById},setTimeout(){},clearTimeout(){}};
 await vm.runInNewContext(code+"\nPromise.all([checkUpdate(),checkUpdate()])",context);
 assert.deepEqual(calls,["install","error"].includes(choice)?["check_update","install_update"]:["check_update"]);
 assert.equal(elements["update-dialog"].open,false);
 assert.match(elements.status.textContent,{later:/暂缓/,install:/已安装/,error:/校验失败/,none:/暂无/}[choice]);
}
console.log("Update UI PASS");
