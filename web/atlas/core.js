// 所有导航共享同一份 WebAssembly 目录。索引只在启动时构造一次。
const repo='/*REPOSITORY*/';
const esc=escapeHTML;
const uniq=a=>[...new Set(a)];
const count=(a,fn)=>a.reduce((n,x)=>n+Number(fn(x)),0);
const pressed=v=>' aria-pressed="'+Boolean(v)+'"';
const main=$('main');
const paths={rust:'Rust 源码',people:'主体',article:'条文',links:'关联',score:'总谱',lab:'演算',code:'源码'};
const defaults={rust:'ClauseQuery',people:'立法会',article:'27',links:'49',score:'27',lab:'government',code:'flow'};
const path=(view,arg)=>'#'+view+'/'+encodeURIComponent(arg);
const objectAt=n=>/^\d{1,3}$/.test(n)?entries[Number(n)]:null;
const chapter=p=>p.chapter?'第'+han[p.chapter]+'章':p.id?'附件':'序言';
const shortChapters=['序言','总则','中央与特区','居民权利义务','政治体制','经济','教育与社会','对外事务','解释与修改','附则','附件'];
const part=p=>p.id>160?10:p.chapter;
const source=(file,line)=>repo+'/blob/main/'+file+'#L'+line;
const ref=(id,label=entries[id].label,focus='')=>`<button class="ref" data-article="${id}" data-focus="${focus}">${esc(label)}</button>`;
const person=name=>`<button class="person" data-person="${esc(name)}">${esc(name)}</button>`;
const kinds=new Map(), people=new Map();
let view, key, chapters, mentions;
function indexBook(){
  chapters=shortChapters.map((_,i)=>entries.filter(p=>part(p)===i));
  mentions=entries.flatMap(p=>p.clauses.map(([who,kind,text],i)=>({p,i,who,kind,text})));
  for(const row of mentions) {
    for(const [map,key] of [[kinds,row.kind],[people,row.who]]) {
      if(!map.has(key)) map.set(key,[]);
      map.get(key).push(row);
    }
  }
}
function pageTitle(title,desc,tools='') {
  return `<div class="page-head"><div><h1>${esc(title)}</h1><p>${esc(desc)}</p></div>${tools}</div>`;
}
function articleSelect(p,action){
  return `<label class="select-wrap"><select data-select="${action}" aria-label="选择条文">${chapters.map((list,i)=>
    `<optgroup label="${shortChapters[i]}">${list.map(q=>`<option value="${q.id}" ${q===p?'selected':''}>${q.label}　${esc(q.title)}</option>`).join('')}</optgroup>`).join('')}</select>${icon('chevron','down')}</label>`;
}
function pager(p,side=false,tab='article'){
  const nextButton=(dir,caption)=>{
    const q=entries[p.id+dir];
    const glyph=icon('chevron',dir<0?'back':'');
    const name=`class="icon-button" aria-label="${caption}"`;
    if(!q) return `<button ${name} disabled>${glyph}</button>`;
    const attr=`${name} title="${q.label} · ${esc(q.title)}"`;
    return side?`<button ${attr} data-article="${q.id}">${glyph}</button>`:
      `<a ${attr} href="${path(tab,q.id)}">${glyph}</a>`;
  };
  return `<div class="pager">${nextButton(-1,'上一条')}${nextButton(1,'下一条')}</div>`;
}
function articleRow(p,focus='',hint='') {
  return `<button class="row" data-article="${p.id}" data-focus="${focus}"><span class="n">${p.label}</span>
    <span class="row-main"><b>${esc(p.title)}</b>${hint?`<small>${esc(hint)}</small>`:''}</span>${icon('chevron')}</button>`;
}
function actions(p){
  return `<div class="actions">
    <a href="${path('links',p.id)}">${icon('network')}关联图</a>
    <a href="${path('code',p.id)}">${icon('code')}条文源码</a>
    <a href="${apiLink('Provision',p.id)}">Provision</a>
    <a href="reader.html#${p.id}">${icon('book')}研读本</a>
    ${p.chapter?`<a href="${path('score',p.id)}">${icon('bars')}总谱</a>`:''}</div>`;
}
function official(p){
  const docs=p.instruments.map(([id,url])=>outside(url,'文件 '+id)).join('');
  return `<div class="official"><div class="links"><span>政府网站原文</span>${languageLink(p.url,'简体','zh-Hans')}${languageLink(p.url.replace('/sc/','/tc/'),'繁體','zh-Hant-HK')}${outside(p.url.replace('/sc/','/en/'),'English')}</div>
    ${docs?`<div class="links"><span>相关注释</span>${docs}${p.id===163?outside(data.national,'在港实施清单'):''}</div>`:''}
    <p>${esc(data.notice)}</p></div>`;
}
function ruleRows(rules) {
  return rules.map(s=>`<a class="row" href="${path('lab',s.id)}">${icon('sliders')}<span class="row-main">${esc(s.title)}</span>${icon('arrow')}</a>`).join('');
}
function articleBody(p,side=false,focus='') {
  const rules=allFor(p);
  const where=p.chapter?[chapter(p),data.chapters[p.chapter-1],p.section].filter(Boolean).join('　·　'):'中华人民共和国香港特别行政区基本法';
  const heading=side?'h2':'h1', subtitle=side?'h3':'h2';
  const clauses=p.clauses.map(([who,kind,text],i)=>`<div class="paragraph${focus.split(',').includes(String(i))?' targeted':''}">
      <div class="clause-head"><small>${String(i+1).padStart(2,'0')}</small>${person(who)}<span>${esc(kind)}</span></div>
      <p>${esc(text)}。</p></div>`).join('');
  return `<article class="entry">
    <div class="trail"><span>${esc(where)}</span>${pager(p,side)}</div>
    <${heading} ${side?'id="sheet-heading"':''}><small>${p.han}</small>${esc(p.title)}</${heading}>
    <div class="subhead"><b>条文转述</b>${outside(p.url,'政府网站原文')}</div>
    ${clauses}${actions(p)}
    ${rules.length?`<${subtitle} class="section-head">相关演算</${subtitle}>${ruleRows(rules)}`:''}
    ${p.related.length?`<${subtitle} class="section-head">关联阅读</${subtitle}><div class="related">${p.related.map(n=>articleRow(entries[n])).join('')}</div>`:''}
    ${official(p)}
  </article>`;
}
function articlePage(p){
  const items=chapters.map((list,i)=>{
    const name=i===10?'三个附件':data.chapters[i-1];
    if(!i) return `<a class="single" href="#article/0"${selected(p.id,0)}>序言</a>`;
    return `<details ${i===part(p)?'open':''}><summary>${i===10?'':`<small>第${han[i]}章</small>`}<span>${esc(name)}</span>${icon('chevron')}</summary>
      <div class="index-nums${i===10?' annex-list':''}">${list.map(q=>`<a href="#article/${q.id}"${selected(p.id,q.id)} title="${esc(q.title)}" aria-label="${q.label} ${esc(q.title)}">${i===10?q.label:q.id}</a>`).join('')}</div></details>`;
  }).join('');
  mount(main, `<div class="read-grid"><aside class="book-index sticky"><div class="subhead"><b>条文目录</b><span>九章 · 160 条</span></div>${items}</aside>
    <div class="mobile-select">${articleSelect(p,'article')}</div>${articleBody(p)}</div>`);
  const active=main.querySelector('.book-index [aria-current]');
  if(active) active.parentElement.closest('aside').scrollTop=Math.max(0,active.offsetTop-250);
}

// 侧栏保存逐层的条目和该层滚动位置。翻阅侧栏不会改动主视图。
const stack=[];
const sheet=$('sheet'), sheetContent=$('sheet-reading');
function openSide(type,value,focus=''){
  const previous=stack.at(-1);
  if(previous) previous.scroll=sheetContent.scrollTop;
  if(previous?.type!==type || previous?.value!==value || previous?.focus!==focus)
    stack.push({type,value,focus,scroll:0});
  showSide(true);
}
function showSide(jump=false) {
  const {type,value,focus,scroll}=stack.at(-1);
  const labels=stack.map((item,i)=>`<button data-level="${i}"${selected(i,stack.length-1)}>${esc(item.type==='article'?entries[item.value].label:item.value)}</button>`);
  mount($('crumbs'), labels.join(icon('chevron')));
  $('full').href=path(type,value);
  sheet.querySelector('[data-pop]').disabled=stack.length<2;
  mount(sheetContent, type==='article'?articleBody(entries[value],true,focus):personDetail(value));
  if(!sheet.open) sheet.showModal();
  sheetContent.focus({preventScroll:true});
  sheetContent.scrollTop=scroll;
  $('crumbs').scrollLeft=$('crumbs').scrollWidth;
  const hit=sheetContent.querySelector('.targeted');
  if(jump&&hit&&hit.getBoundingClientRect().bottom>innerHeight-50)
    sheetContent.scrollTop+=hit.getBoundingClientRect().top-sheetContent.getBoundingClientRect().top-60;
}
function backTo(i){
  if(i>=0 && i<stack.length) {
    stack.length=i+1;
    showSide();
  }
}

let searchIndex=0;
function find(query=''){
  $('query').value=query;
  showMatches();
  $('finder').showModal();
  $('query').focus();
}
function showMatches(){
  const input=searchText($('query').value.trim().toLowerCase());
  const terms=input.split(/\s+/);
  const match=text=>terms.every(t=>text.toLowerCase().includes(t));
  const number=input.match(/^(?:第)?(\d+)(?:条)?$/);
  const exact=input && entries.find(p=>p.han===input||p.label===input||
    (p.chapter&&p.han.slice(1,-1)===input) || (p.id>160&&'附件'+(p.id-160)===input));
  const results=input?entries.filter(p=>exact?p===exact:number?p.id===Number(number[1])&&p.chapter:
    match([p.label,p.han,p.title,...p.clauses.flat()].join(' '))):[75,27,24,49,158,162].map(id=>entries[id]);
  const actors=input&&!exact&&!number?[...people.keys()].filter(match):[];
  const rules=data.scenarios.filter(s=>input?match([s.title,s.id,...s.sources.flatMap(n=>[entries[n].label,entries[n].han])].join(' ')):['government','dispute','nominate'].includes(s.id));
  const labels=actors.length?`<h3>主体 · ${actors.length}</h3><div class="people-links">${actors.map(person).join('')}</div>`:'';
  const rows=results.map(p=>{
    const i=input&&!exact&&!number?p.clauses.findIndex(c=>match(c.join(' '))):-1;
    return articleRow(p,i<0?'':i,i<0?'':p.clauses[i][2]);
  }).join('');
  const html=apiMatches(input,match)+labels+(rows?`<h3>${input?'条文 · '+results.length:'常用条文'}</h3>${rows}`:'')+
    (rules.length?`<h3>演算 · ${rules.length}</h3>${ruleRows(rules)}`:'');
  mount($('matches'), html||'<p class="empty">未找到匹配项。可试「通讯」「立法会」或「75」。</p>');
  $('matches').scrollTop=0;
  searchIndex=0;
  focusMatch(0);
}
function focusMatch(offset,open=false){
  const items=[...$('matches').querySelectorAll('a,button')];
  if(!items.length) return;
  items[searchIndex]?.classList.remove('chosen');
  searchIndex=(searchIndex+items.length+offset)%items.length;
  const item=items[searchIndex];
  item.classList.add('chosen');
  if(open) item.click();
  else if(offset) item.scrollIntoView({block:'nearest'});
}
