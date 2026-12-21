// 模块目录只提供导读，定义与行号均由 examples/reader.rs 从同一份 Rust 源文件提取。
const api = {
  ClauseQuery: ['Trait','规范查询','按主体查询一条或一章中的规范。点数字看结果，试试从第 27 条翻到第 28 条。'],
  Provision: ['Struct','条文','一条正文、一项附件或序言对应一个 Provision。各字段旁显示当前条文中的值。'],
  Clause: ['Struct','规范','每项规范由主体、性质和转述组成。选择下方一项，查看它在三个字段中的值。'],
  Chapter: ['Struct','章','九章各自持有按条号排列的条文切片。序言和三个附件另列。'],
  Bill: ['Struct','法案','普通法案以当前阶段和本任期的解散记录为状态。每次调用 apply 处理一个事件。'],
  Scenario: ['Struct','演算场景','命令行与网页使用同一份参数定义。选择演算场景，读它所调用的 Rust 函数。'],
  Report: ['Struct','演算报告','演算报告列出各项检查和摘要。输入不合法时，函数另行返回 InputError。'],
  Check: ['Struct','检查项','每个检查项保留条件名称、是否满足和核对依据。'],
  Id: ['Enum','条号','正文、序言与附件使用不同的枚举成员。换一项，看编号如何变化。'],
  Actor: ['Enum','主体','主体来自词表宏生成的枚举。点名称可查阅涉及该主体的条文。'],
  Kind: ['Enum','规范性质','每一行转述标注一种性质。权利、保障、禁止与例外在书中分别标记。'],
  Stage: ['Enum','法案阶段','法案按事件从一个阶段进入另一个阶段。选择下方的步骤可查阅对应条文。'],
  Event: ['Enum','程序事件','把每一步的事实作为事件参数传给 Bill::apply。状态不允许该事件时，法案停留在原阶段。'],
  provision_macro: ['Macro','条文','每次调用生成一条 Provision。主体与规范性质由 Rust 在编译时核对。'],
  article: ['Function','按条号查阅','按条号定位章，再按章内位置取出条文。只有正文的条号在 1 至 160 之间。'],
};
const methodNames = {clauses:'全部规范', for_actor:'指定主体', rights_of:'标作权利'};
const docState = {id:27, actor:'香港居民', method:'rights_of', chapter:false, clause:0, rule:null};
const rulePages = new Set(['Scenario','Report','Check']);
const symbol = name=>name==='provision_macro'?'条文!':name;
const apiTitle = name=>api[name][0]+' '+symbol(name);
function apiLink(name,id=docState.id){
  const target=rulePages.has(name)&&docState.rule&&id===docState.id?docState.rule:id;
  return path('rust',name)+(target===27?'':'/'+target);
}
const apiSymbol = word=>word==='条文!'?'provision_macro':Object.hasOwn(api,word)?word:null;
const apiSource = name=>decoder.decode(bytes(functions[name]));
const apiModule = name=>sourceRefs[name][0].replace(/^src\//,'').replace(/\/mod\.rs$|\.rs$/,'')
  .replace('/query','').replaceAll('/','::');
function apiMatches(input,match){
  if(!input)return '';
  const items=Object.keys(api).filter(name=>match([apiTitle(name),api[name][1],apiModule(name),
    name==='ClauseQuery'?Object.keys(methodNames).join(' '):name==='Bill'?'Bill::apply':''].join(' ')));
  if(!items.length)return '';
  return '<h3>Rust · '+items.length+'</h3>'+items.map(name=>
    `<a class="row" href="${apiLink(name)}"><code>${apiTitle(name)}</code><span class="row-main">${api[name][1]}</span>${icon('arrow')}</a>`).join('');
}
function apiIndex(active){
  let index='', options='', group='';
  for(const [name,[kind,title]] of Object.entries(api)){
    if(group!==kind) {
      group=kind;
      index+=`<h2>${kind}s</h2>`;
    }
    index+=`<a href="${apiLink(name)}" data-api="${name}"${selected(name,active)}><code>${symbol(name)}</code><span>${title}</span></a>`;
    options+=`<option value="${name}" ${name===active?'selected':''}>${apiTitle(name)}　·　${title}</option>`;
  }
  return `<nav class="api-nav sticky" aria-label="Rust 目录">
    <a class="crate" href="#rust/ClauseQuery"><code>hk_basic_law</code><small>/*VERSION*/</small></a>
    ${index}<h2>Methods</h2><a href="#code/flow"><code>Bill::apply</code><span>法案回放</span></a>
  </nav><label class="api-mobile">${icon('menu')}目录${icon('chevron','down')}<select id="doc-item" aria-label="Rust 目录">${options}<option value="flow">Bill::apply　·　法案回放</option></select></label>`;
}
function apiPage(name,p,ruleId){
  if(['Chapter','article'].includes(name)&&!p.chapter)p=entries[1];
  const bill=['Bill','Stage','Event'].includes(name);
  const rule=rulePages.has(name);
  if(bill)p=entries[49];
  docState.rule=null;
  if(rule){
    const s=Object.hasOwn(byName,ruleId)?byName[ruleId]:preferred(p)||preferred(entries[30]);
    docState.rule=s.id;
    if(!s.sources.includes(p.id))p=entries[s.sources[0]];
  }
  current=p;
  docState.id=p.id;
  docState.clause=0;
  if(!p.chapter)docState.chapter=false;
  const [kind,label,intro]=api[name];
  const file=sourceRefs[name][0];
  const query=name==='ClauseQuery';
  const module=apiModule(name);
  mount(main,`<div class="api-layout">
    ${apiIndex(name)}
    <article class="api-article">
      <div class="api-path"><code><a href="#rust/ClauseQuery">hk_basic_law</a><span>::</span>${module}</code></div>
      <div class="api-title"><h1><span>${kind}</span> <code>${symbol(name)}</code></h1><span>${label}</span></div>
      <p class="api-intro">${intro}</p>
      ${bill||rule?'':apiRuler(p)}
      ${apiBlock(name,true)}
      <div id="doc-example"></div>
      ${query?apiImplementors():''}
      <div class="api-end">${esc(data.notice)} ${outside(repo+'/blob/main/'+file,'GitHub')}</div>
    </article></div>`);
  const nav=main.querySelector('.api-nav');
  const here=nav.querySelector('[aria-current]');
  if(here.offsetTop+here.offsetHeight>nav.clientHeight)nav.scrollTop=here.offsetTop-nav.clientHeight/2;
  if(query){
    setupQuery();
    updateQuery();
  }else exampleFor(name,p);
}
function apiRuler(p){
  const bodyOnly=['Chapter','article'].includes(key);
  const min=bodyOnly?1:0, max=bodyOnly?160:entries.length-1;
  const options=entries.slice(min,max+1).map(q=>`<option value="${q.id}" ${p.id===q.id?'selected':''}>${q.label}　${esc(q.title)}</option>`).join('');
  return `<div class="doc-ruler">
    <button data-delta="-1" class="icon-button" aria-label="上一条" ${p.id===min?'disabled':''}>${icon('chevron','back')}</button>
    <input id="doc-range" type="range" min="${min}" max="${max}" value="${p.id}" aria-label="切换条文" aria-valuetext="${p.han}　${esc(p.title)}">
    <button data-delta="1" class="icon-button" aria-label="下一条" ${p.id===max?'disabled':''}>${icon('chevron')}</button>
    <label class="doc-jump"><span id="doc-number">${p.han}</span><span id="doc-caption">${esc(p.title)}</span>${icon('chevron','down')}
      <select id="doc-article" aria-label="选择条文">${options}</select>
    </label>
    <button class="text-action" id="doc-read" data-article="${p.id}">读条文 ${icon('book')}</button>
  </div>`;
}
function apiSelect(id,commit=true){
  const range=$('doc-range');
  if(!range||!entries[id]||id<Number(range.min)||id>Number(range.max))return;
  const p=entries[id];
  current=p;docState.id=id;docState.clause=0;
  if(!p.chapter)docState.chapter=false;
  range.value=id;
  writeAttr(range,'aria-valuetext',p.han+'　'+p.title);
  $('doc-article').value=id;
  writeLabel($('doc-number'),p.han);
  writeLabel($('doc-caption'),p.title);
  $('doc-read').dataset.article=id;
  main.querySelector('[data-delta="-1"]').disabled=id===Number(range.min);
  main.querySelector('[data-delta="1"]').disabled=id===Number(range.max);
  if(key==='ClauseQuery')updateQuery();
  else exampleFor(key,p);
  const hash=apiLink(key);
  if(commit)rememberApiUrl();
  $('sections').querySelector('[data-tab=rust]').href=hash;
  writeAttr($('reader'),'href','reader.html#'+id);
  for(const a of main.querySelectorAll('[data-api]'))a.href=apiLink(a.dataset.api);
  for(const a of main.querySelectorAll('.api-block code a[href^="#rust/"]'))a.href=apiLink(a.hash.split('/')[1]);
}
// 拖动时仅更新内容，等 change 再写入历史，避免触发 Safari 的限制。
function rememberApiUrl(){
  const hash=apiLink(key);
  if(location.hash!==hash)try{history.replaceState(null,'',hash);}catch{}
}
function apiBlock(name,notes=false){
  const [file,line]=sourceRefs[name];
  const sourceRows=apiSource(name).split('\n');
  const end=line+sourceRows.length-1;
  const link=word=>{
    const type=apiSymbol(word);
    return type&&type!==key?apiLink(type):null;
  };
  const html=sourceRows.map((s,i)=>{
    const field=s.match(/^\s+(?:pub )?(?:fn )?([a-z_]+)(?:\(|: |,)/)?.[1];
    const side=notes&&field?`<span class="line-note" data-field="${field}"></span>`:'';
    return `<div class="api-line"><span class="line-n" aria-hidden="true">${line+i}</span><code>${highlighted(s,link)||' '}</code>${side}</div>`;
  }).join('');
  return `<section class="api-block" aria-label="${esc(symbol(name))} 源码">
    <div class="api-bar">${outside(source(file,line)+'-L'+end,esc(file)+':'+line)}
      <button class="text-action" data-copy-item="${name}" aria-label="复制 ${esc(symbol(name))} 源码">${icon('copy')}复制</button>
    </div><div class="api-lines">${html}</div></section>`;
}
function apiImplementors(){
  return `<section class="impl-list"><h2>Implementors <span>实现此接口的类型</span></h2>
    ${['Provision','Chapter'].map(type=>`<div class="impl-section">
      <h3><code><span>impl</span> ClauseQuery <span>for</span> <a data-api="${type}" href="${apiLink(type)}">${type}</a></code></h3>
      ${apiBlock('For'+type)}
    </div>`).join('')}</section>`;
}
function apiNote(field,html){
  const row=main.querySelector('.api-block [data-field="'+field+'"]');
  if(row)mount(row,html);
}
function setupQuery(){
  const actors=data.actors.map(who=>`<option value="${esc(who)}" ${who===docState.actor?'selected':''}>${esc(who)}</option>`).join('');
  mount($('doc-example'),`<section class="query-demo">
    <div class="demo-heading">
      <h2>Examples <span>查询示例</span></h2>
      <div class="api-filters">
        <label class="select-wrap"><select id="doc-actor" aria-label="选择主体">${actors}</select>${icon('chevron','down')}</label>
        <div class="segments"><button data-scope="entry">本条</button><button data-scope="chapter">整章</button></div>
      </div>
    </div>
    <div id="doc-run"></div><div id="doc-output" aria-live="polite"></div>
    <p class="note">分类由本书编者标注。「权利」只统计标为该类的规范，其他类别仍可在条文中查阅。</p>
  </section>`);
  for(const [method,title] of Object.entries(methodNames)){
    apiNote(method,`<button class="method-count" data-method="${method}"><span>${title}</span><b></b>${icon('chevron')}</button>`);
  }
}
function sample(code){
  return `<div class="api-sample">
    <button class="icon-button" data-copy-sample aria-label="复制示例" title="复制示例">${icon('copy')}</button>
    <pre><code>${code.split('\n').map(s=>highlighted(s,word=>apiSymbol(word)?apiLink(apiSymbol(word)):null)).join('\n')}</code></pre>
  </div>`;
}
function apiLookup(p,chapter=false){
  if(!p.chapter){
    return ['find, Id',p.id===0?'find(Id::Preamble).unwrap()':`find(Id::Annex(${p.id-160})).unwrap()`];
  }
  const call=`article(${p.id}).unwrap()`;
  return ['article',chapter?call+'.chapter().unwrap()':call];
}
function updateQuery(){
  const {actor,method,chapter}=docState;
  const p=current;
  const scope=chapter?chapters[p.chapter]:[p];
  const rows=scope.flatMap(q=>q.clauses.map(([who,kind,text],i)=>({q,i,who,kind,text})));
  const result=read(rust.query_clauses(p.id,data.actors.indexOf(actor),Number(chapter)));
  const matching=method==='clauses'?rows:result[method].map(i=>rows[i]);
  const labels={clauses:'全部规范',for_actor:actor,rights_of:'权利'};
  for(const b of main.querySelectorAll('[data-method]')){
    const id=b.dataset.method;
    const count=id==='clauses'?result.clauses:result[id].length;
    b.setAttribute('aria-pressed',String(method===id));
    writeAttr(b,'aria-label',id+' · '+labels[id]+' '+count+' 项');
    writeLabel(b.querySelector('span'),labels[id]);
    writeLabel(b.querySelector('b'),count+' 项');
  }
  for(const b of main.querySelectorAll('[data-scope]')){
    b.setAttribute('aria-pressed',String(chapter===(b.dataset.scope==='chapter')));
    b.disabled=b.dataset.scope==='chapter'&&!p.chapter;
  }
  const [imports,lookup]=apiLookup(p,chapter);
  const who=method==='clauses'?'':'Actor::'+actor;
  const name=chapter?'chapter':'law';
  const code=`use hk_basic_law::{${imports}, ${who?'Actor, ':''}ClauseQuery};\n\nlet ${name} = ${lookup};\nlet items = ${name}.${method}(${who});\nassert_eq!(items.count(), ${matching.length});`;
  mount($('doc-run'),sample(code));
  const title=chapter?'第'+han[p.chapter]+'章':p.han;
  mount($('doc-output'),`<div class="query-summary">
    <span>${icon('check')}${title}　·　${methodNames[method]} ${matching.length} 项</span><small>Rust · WebAssembly</small></div>
    ${matching.length?matching.map(({q,i,who,kind,text})=>`<button class="query-row" data-article="${q.id}" data-focus="${i}">
      <small>${q.label} ${String(i+1).padStart(2,'0')}</small>
      <span class="row-kind">${esc(who)} · ${esc(kind)}</span>
      <span>${esc(text)}</span>${icon('chevron')}</button>`).join(''):
      `<p class="no-rows">没有符合这项筛选的规范。<button data-show-all>查看全部 ${result.clauses} 项</button></p>`}`);
}
function exampleFor(name,p){
  const id=p.id, dest=$('doc-example');
  const idExpr=p.chapter?'Article('+id+')':id?'Annex('+(id-160)+')':'Preamble';
  const details=(title,html)=>mount(dest,`<h2>${title}</h2>${html}`);
  const link=`<a class="inline-link" href="#code/${id}">${icon('code')}逐行对照 ${p.label}</a>`;
  const sourceLink=outside(source(p.file,p.line),esc(p.file)+':'+p.line);
  const raw=`<div class="demo-links">${link}${sourceLink}</div>`;
  if(['Bill','Event','Stage'].includes(name)){
    const {steps}=read(rust.replay(60,60,3));
    apiNote('stage','Stage::'+steps[0]);
    apiNote('dissolved_this_term','false');
    details(`Bill::apply <span>法案回放</span>`,`<p class="note">示例采用两轮各 60 票赞成及再次拒签的路径，其他前提和程序选择见逐步回放。</p>
      <div class="stage-list">${steps.map((item,i)=>{
        const [text,article]=stages[item];
        return `<button data-article="${article}"><small>${i+1}</small><code>${item}</code><span>${text}</span>${icon('chevron')}</button>`;
      }).join('')}</div><div class="actions"><a href="#code/flow">${icon('play')}逐步回放与源码</a><a href="#lab/dispute">${icon('sliders')}演算条件</a></div>`);
    return;
  }
  if(rulePages.has(name)){
    const s=byName[docState.rule], values=s.fields.map(f=>f.initial);
    const result=read(rust.evaluate(s.idx,values.length,...values));
    const [label,passed,detail]=result.checks[0];
    const fields={id:s.id,title:s.title,sources:s.sources.map(n=>entries[n].label).join('、'),
      fields:s.fields.length+' 项输入',evaluate:sourceRefs[s.id][0],note:'见下方说明',
      checks:result.checks.length+' 项检查',summary:result.summary,label,passed:String(passed),detail};
    for(const [f,v] of Object.entries(fields))apiNote(f,esc(v));
    details(`Examples <span>演算示例</span>`,`<div class="demo-links"><b>${esc(s.title)}</b>${scenarioSelect(s,'rust')}</div>
      ${sample(`use hk_basic_law::rules::scenarios::scenario;\n\nlet rule = scenario("${s.id}").unwrap();\nlet report = rule.run(&[${values.join(', ')}]).unwrap();\nassert_eq!(report.passed(), ${result.passed});`)}
      ${citations(s)}<div class="actions"><a href="#code/${s.id}">${icon('code')}对照函数</a><a href="#lab/${s.id}">${icon('sliders')}修改参数</a></div>`);
    return;
  }
  const c=docState.clause;
  if(name==='Provision'){
    apiNote('id','Id::'+idExpr);
    apiNote('title',esc(p.title));
    apiNote('clauses',`<a href="${apiLink('Clause')}">${p.clauses.length} 项规范 ${icon('chevron')}</a>`);
    apiNote('links',p.links.length?p.links.map(n=>ref(n)).join(' '):'[]');
    apiNote('file',sourceLink);
    apiNote('line',String(p.line));
    apiNote('rust',link);
  }
  if(name==='Clause'){
    const [who,kind,text]=p.clauses[c];
    apiNote('actor',person(who));apiNote('kind',esc(kind));apiNote('text',esc(text));
    details(`Fields <span>选择规范</span>`,p.clauses.map(([who,kind,text],i)=>
      `<button class="row" data-clause="${i}"${pressed(c===i)}><span class="n">${i+1}</span><span class="row-main"><small>${esc(who)} · ${esc(kind)}</small>${esc(text)}</span>${icon('chevron')}</button>`).join('')+raw);
    return;
  }
  if(name==='Chapter'){
    const list=chapters[p.chapter];
    apiNote('number',p.chapter+'');apiNote('title',esc(data.chapters[p.chapter-1]));
    apiNote('articles',list.length+' 条');
    details(`Articles <span>第${han[p.chapter]}章</span>`,`<div class="related">${list.map(q=>articleRow(q)).join('')}</div>`);
    return;
  }
  if(name==='Actor'||name==='Kind'){
    const names=uniq(p.clauses.map(row=>row[name==='Actor'?0:1]));
    const tags=name==='Actor'?data.actors.map(person).join(''):
      [...kinds].map(([kind,rows])=>`<button class="ref" data-article="${rows[0].p.id}" data-focus="${rows[0].i}">${esc(kind)}　${rows.length}</button>`).join('');
    details(`Variants <span>${name==='Actor'?'全书主体':'性质与项目数'}</span>`,
      `<p class="api-intro">${p.han}　·　${esc(names.join('、'))}</p><div class="people-links">${tags}</div>`+raw);
    return;
  }
  const [imports,lookup]=apiLookup(p);
  const example=name==='article'?
    `use hk_basic_law::article;\n\nlet law = ${lookup};\nassert_eq!(law.title, ${JSON.stringify(p.title)});`:
    name==='Id'?`use hk_basic_law::{${imports}${p.chapter?', Id':''}};\n\nlet law = ${lookup};\nassert_eq!(law.id, Id::${idExpr});`:p.rust;
  details(`Examples <span>${p.han}　·　${esc(p.title)}</span>`,sample(example)+raw);
}
function apiClick(el){
  if(view!=='rust')return false;
  const d=el.dataset;
  if(d.delta)apiSelect(current.id+Number(d.delta));
  else if(d.method||'showAll' in d){
    docState.method=d.method||'clauses';
    updateQuery();
    if(d.method&&$('doc-output').getBoundingClientRect().top>innerHeight-100)
      $('doc-example').scrollIntoView({block:'start'});
    if('showAll' in d)main.querySelector('[data-method=clauses]').focus({preventScroll:true});
  }
  else if(d.scope){docState.chapter=d.scope==='chapter';updateQuery();}
  else if('clause' in d){
    docState.clause=Number(d.clause);
    exampleFor(key,current);
    main.querySelector('[data-clause][aria-pressed=true]').focus({preventScroll:true});
  }
  else if(d.copyItem)copyCode(apiSource(d.copyItem));
  else if('copySample' in d)copyCode(el.closest('.api-sample').querySelector('pre').textContent);
  else return false;
  return true;
}
