// 可选的跨平台对照测试。只需要 Node.js 及本机 debug 版本的 basic-law。
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { join } from 'node:path';

const exe = join(process.env.CARGO_TARGET_DIR || 'target', 'debug', process.platform==='win32'?'basic-law.exe':'basic-law');
const html=readFileSync(process.argv[2] || 'dist/index.html','utf8');
const encoded=html.match(/WebAssembly\.Module\(bytes\('([a-zA-Z0-9+/=]+)'\)\)/)?.[1];
assert(encoded,'阅读器中没有嵌入 WebAssembly');
const {instance:{exports:wasm}}=await WebAssembly.instantiate(Buffer.from(encoded,'base64'));
function read(v) {
  const bytes=new Uint8Array(wasm.memory.buffer, Number(v&0xffffffffn), Number(v>>32n));
  return JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));
}
const data=read(wasm.catalogue());
assert.equal(data.entries.length,164);
assert.equal(new Set(data.entries.map(p=>p.id)).size,164);
assert.deepEqual(data.entries.map(p=>p.id),Array.from({length:164},(_,i)=>i));
assert.equal(data.chapters.length,9);
assert.equal(data.scenarios.length,new Set(data.scenarios.map(s=>s.id)).size);
for (const item of data.entries) {
  const cli=spawnSync(exe,['rust',item.label],{encoding:'utf8'});
  if(cli.error) throw cli.error;
  assert.equal(cli.status,0,item.label);
  assert.equal(cli.stdout.replaceAll('\r\n','\n').trim(),item.rust+'\n\n'+data.notice,item.label);
}
console.log('条文定义对照通过，共 '+data.entries.length+' 项。');
assert(read(wasm.evaluate(999,0)).error);
assert(read(wasm.evaluate(0,7)).error);
let count=0;
for(const s of data.scenarios){
  assert(s.fields.length<=6);
  for(const params of [s.fields.map(f=>f.initial),s.fields.map(()=>0),s.fields.map(f=>f.max)]){
    const report=read(wasm.evaluate(s.idx,params.length,...params));
    const cli=spawnSync(exe,['run',s.id,...params.map(String)],{encoding:'utf8'});
    if(cli.error) throw cli.error;
    assert.equal(cli.status,report.error?2:0,s.id);
    if(report.error) assert(cli.stderr.includes(report.error),s.id);
    else {
      assert(cli.stdout.includes(report.summary),s.id);
      assert.equal(report.passed,report.checks.every(([,ok])=>ok));
      for (const [name,ok,text] of report.checks) assert(cli.stdout.includes((ok?'✓ ':'× ')+name+'　'+text),s.id);
    }
    count++;
  }
}
console.log('Rust / WebAssembly 对照通过，共 '+count+' 组输入，覆盖 '+data.scenarios.length+' 个场景。');
// 关联的方向、行号和许可也属于可离线核对的发布内容。
for (const file of ['LICENSE','web/fonts/OFL-HK.txt','web/fonts/OFL-SC.txt']){
  const notice=readFileSync(file,'utf8');
  assert(html.includes(notice.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')),file);
}
assert(html.includes('<html lang="zh-Hant-HK">'));
assert(!html.includes('/*REPOSITORY*/'));
for (const region of ['hk','sc']){
  const font=readFileSync('web/fonts/serif-'+region+'.woff2');
  assert.equal(font.toString('ascii',0,4),'wOF2');
  assert(html.includes('data:font/woff2;base64,'+font.toString('base64')),region);
}
assert(html.includes('data:image/svg+xml;base64,'+readFileSync('web/court.svg').toString('base64')));
console.log('默认繁体、离线字型、图标及许可核对通过。');
assert(!/\/Users\/|[A-Za-z]:\\Users\\/i.test(Buffer.from(encoded,'base64').toString('utf8')),
  'WebAssembly 包含本机路径。请运行 sh web/build.sh 重建。');
assert.deepEqual(data.seats,[40,30,20]);
assert.equal(data.entries.flatMap(p=>p.clauses).length,336);
const files=new Map();
function fileLines(file) {
  assert.match(file,/^src\/(book|rules)\/[a-z]+\.rs$/);
  if(!files.has(file))files.set(file,readFileSync(file,'utf8').split(/\r?\n/));
  return files.get(file);
}
for(const item of data.entries) {
  const actual=fileLines(item.file)[item.line-1];
  const header=item.rust.split('[')[0];
  assert(actual.includes(header),item.label+' 的宏位置已改变');
  const back=data.entries.filter(p=>p.links.includes(item.id)).map(p=>p.id);
  assert.deepEqual(new Set(item.related),new Set([...item.links,...back]));
}
for (const id of [...data.scenarios.map(s=>s.id),'apply']) {
  const code64=html.match(new RegExp('\\b'+id+": '([A-Za-z0-9+/=]+)'"))?.[1];
  const ref=html.match(new RegExp('\\b'+id+":\\['(src/rules/[a-z]+\\.rs)',(\\d+)\\]"));
  assert(code64 && ref,id);
  const code=Buffer.from(code64,'base64').toString('utf8').split('\n');
  const start=Number(ref[2])-1;
  const actual=fileLines(ref[1]).slice(start,start+code.length);
  assert.deepEqual(code.map(s=>s.trimStart()),actual.map(s=>s.trimStart()),id);
}
console.log('许可、条文关联与 GitHub 源码位置对照通过。');

// 浏览器的三个计数和每个可点开的段落都要与逐条筛选吻合。
const query=(id,actor,chapter=0)=>read(wasm.query_clauses(id,actor,chapter));
assert.equal(new Set(data.actors).size,50);
assert.equal(query(164,0),null);
assert.equal(query(27,50),null);
assert.equal(query(0,0,1),null);
assert.equal(query(163,0,1),null);
assert.equal(query(27,0,2),null);
function checkQueries(id,rows,chapter){
  for(const [i,actor] of data.actors.entries()){
    const hits=rows.flatMap(([who],idx)=>who===actor?[idx]:[]);
    assert.deepEqual(query(id,i,chapter),{
      clauses:rows.length,for_actor:hits,rights_of:hits.filter(idx=>rows[idx][1]==='权利')
    },[id,actor,chapter].join('/'));
  }
}
for(const p of data.entries)checkQueries(p.id,p.clauses,0);
for(let number=1;number<=9;number++){
  const entries=data.entries.filter(p=>p.chapter===number);
  checkQueries(entries[0].id,entries.flatMap(p=>p.clauses),1);
}
console.log('ClauseQuery 逐条与整章查询通过，共 8,650 组输入。');
if(html.includes('id="sections"')){
  const names=['ClauseQuery','ForChapter','ForProvision','Provision','Chapter','Clause','Id',
    'Actor','Kind','Bill','Stage','Event','Report','Scenario','Check','article','provision_macro'];
  for(const name of names){
    const encoded=html.match(new RegExp('\\b'+name+": '([A-Za-z0-9+/=]+)'"))?.[1];
    const ref=html.match(new RegExp('\\b'+name+":\\['(src/(?:book|rules)/[a-z]+\\.rs)',(\\d+)\\]"));
    assert(encoded && ref,name);
    const lines=Buffer.from(encoded,'base64').toString('utf8').split('\n');
    const start=Number(ref[2])-1;
    assert.deepEqual(lines,fileLines(ref[1]).slice(start,start+lines.length),name);
  }
  console.log('Rust 文档中的 '+names.length+' 段类型、宏、函数与实现和源文件一致。');
}

const replay=(a,b,branch)=>read(wasm.replay(a,b,branch));
const signature='SignedAndPublished';
const refusal='ResignationRequired';
const early=['Passed','Returned'];
const after=[...early,'Repassed','Dissolved','NewCouncil'];
assert.deepEqual(replay(0,0,0).steps,['Passed',signature]);
assert.deepEqual(replay(60,0,1).steps,[...early,'Repassed',signature]);
assert.deepEqual(replay(60,60,2).steps,[...after,'RepassedAfterElection',signature]);
assert.deepEqual(replay(60,60,3).steps,[...after,'RepassedAfterElection',refusal]);
assert(replay(91,0,1).error);
assert(replay(0,91,2).error);
assert(replay(1,1,4).error);
for(const first of [0,59,60,61,90])for(const second of [0,59,60,61,90]){
  const {steps,stopped}=replay(first,second,3);
  const result=read(wasm.evaluate(data.scenarios.find(s=>s.id==='dispute').idx,3,first,second,1));
  assert.equal(steps.at(-1)===refusal,result.passed);
  if(first<60)assert.deepEqual(steps,early);
  else if(second<60)assert.deepEqual(steps,after);
  assert.equal(!!stopped,!result.passed);
}
console.log('四种法案回放路径与 25 组两轮表决边界对照通过。');
