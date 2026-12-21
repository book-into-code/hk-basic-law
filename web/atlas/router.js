const last={...defaults};
function remember(which,value){
  last[which]=value;
  key=value;
  current=objectAt(value);
  if(current){
    writeAttr($('reader'), 'href', 'reader.html#'+value);
    pageName(current.label+' · '+current.title+'｜'+paths[which]+' · 香港基本法');
  }
  const hash=path(which,value);
  try{history.replaceState(null,'',hash);}catch{}
  const active=$('sections').querySelector('[aria-current]');
  if(active&&which!=='code')active.href=hash;
  if(current){
    const rustTab=$('sections').querySelector('[data-tab=rust]');
    rustTab.href=apiLink('ClauseQuery',current.id);
    if(which==='code')main.querySelector('.code-links>a').href=apiLink('Provision',current.id);
  }
}
function navigate(hash,reset=true){
  if(location.hash!==hash) {
    try { history.pushState(null,'',hash); }
    catch { location.hash=hash; return; }
  }
  render(reset);
}
function render(reset=true){
  for(const panel of document.querySelectorAll('dialog[open]'))panel.close();
  graphObserver.disconnect();scoreObserver.disconnect();
  const [which,raw,number]=location.hash.slice(1).split('/');
  view=Object.hasOwn(paths,which)?which:'rust';
  try{key=decodeURIComponent(raw||'');}catch{key='';}
  if(view==='people')key=searchText(key);
  const p=objectAt(key);
  const valid=view==='rust'?Object.hasOwn(api,key):view==='people'?people.has(key):
    view==='lab'?Object.hasOwn(byName,key):
    view==='code'?key==='flow'||p||Object.hasOwn(byName,key):
    view==='score'?p?.chapter:p;
  if(!valid) key=defaults[view];
  else if(p)key=String(p.id);
  last[view]=key;
  current=view==='rust'?(objectAt(number)||entries[27]):objectAt(key);
  scenario=null;
  const tab=view==='code'?'rust':view;
  mount($('sections'), Object.entries(paths).filter(([id])=>id!=='code').map(([id,title])=>{
    const target=id==='rust'?apiLink(current&&view!=='rust'?'ClauseQuery':last.rust,current?.id??docState.id):path(id,last[id]);
    return `<a href="${target}" data-tab="${id}"${selected(id,tab)}>${id==='rust'?'<b>Rust</b><span> 源码</span>':title}</a>`;
  }).join(''));
  main.dataset.view=view;
  switch(view){
    case 'rust':apiPage(key,current,number);break;
    case 'people':subjectPage(key);break;
    case 'article':articlePage(current);break;
    case 'links':graph(current);break;
    case 'score':scorePage(current);break;
    case 'lab':calculation(byName[key]);break;
    case 'code':codePage(key);break;
  }
  if(view==='rust'){
    $('sections').querySelector('[data-tab=rust]').href=apiLink(key);
    if(docState.rule)scenario=byName[docState.rule];
  }
  const heading=view==='rust'?apiTitle(key):current?current.label+' · '+current.title:scenario?scenario.title:view==='code'?'法案回放':key;
  pageName(heading+'｜'+paths[view]+' · 香港基本法');
  writeAttr($('reader'), 'href', 'reader.html#'+(current?.id??scenario?.sources[0]??(view==='people'?intros[key]?.[0]??people.get(key)[0].p.id:49))+(scenario?'/'+scenario.id:''));
  if(reset)window.scrollTo(0,0);
}
function theme(toggle=false) {
  const root=document.documentElement;
  if(toggle) {
    root.dataset.theme=root.dataset.theme==='dark'?'light':'dark';
    try{localStorage.setItem('hk-basic-law-theme',root.dataset.theme);}catch{}
  }
  const night=root.dataset.theme==='dark';
  $('theme').innerHTML=icon(night?'sun':'moon');
  const caption=night?'切换日间模式':'切换夜间模式';
  writeAttr($('theme'), 'title', caption);
  writeAttr($('theme'), 'aria-label', caption);
  document.querySelector('meta[name="theme-color"]').content=night?'#15212b':'#faf9f6';
}
function handleClick(e){
  const el=e.target.closest('a,button');
  if(!el) {
    if(e.target.matches('dialog')) {
      const b=e.target.getBoundingClientRect();
      if(e.clientX<b.left||e.clientX>b.right||e.clientY<b.top||e.clientY>b.bottom)e.target.close();
    }
    if(e.target.closest('.track,.numbers'))chooseColumn(columnAt(e));
    return;
  }
  if(el.tagName==='A'){
    if(e.ctrlKey||e.metaKey||e.shiftKey||e.altKey)return;
    const href=el.getAttribute('href');
    if(!href.startsWith('#'))return;
    e.preventDefault();
    if(el.id==='skip'){main.focus();return;}
    navigate(href);
    return;
  }
  const d=el.dataset;
  if(apiClick(el))return;
  if('close' in d) {el.closest('dialog').close();return;}
  if(el.closest('#matches'))$('finder').close();
  if('article' in d){
    if(el.closest('.track'))chooseColumn(d.article);
    openSide('article',Number(d.article),d.focus);
  } else if(d.person)openSide('people',d.person);
  else if('pop' in d)backTo(stack.length-2);
  else if('level' in d)backTo(Number(d.level));
  else if('kind' in d){actorFilters.get(key).kind=d.kind;filterRows();}
  else if('dist' in d){
    const f=actorFilters.get(key);
    f.chapter=f.chapter===d.dist?'':d.dist; f.kind='';filterRows();
    if(innerWidth<770)main.querySelector('.profile-list').scrollIntoView({block:'start'});
  } else if('tour' in d){
    tour=Number(d.tour);navigate(path('links',tours[tour][1][0]),false);
    main.querySelector('[data-tour][aria-pressed=true]')?.focus({preventScroll:true});
  } else if(d.scoreMode){
    scoreMode=d.scoreMode;drawScore();
  } else if(d.pick)chooseColumn(d.pick);
  else if(d.rule){
    navigate(path(view,d.rule),false);
    main.querySelector('.vote-modes [aria-pressed=true]')?.focus({preventScroll:true});
  } else if(d.change){
    const input=el.parentElement.querySelector('input');
    input.value=Math.max(0,Math.min(Number(input.max),Math.trunc(Number(input.value))+Number(d.change)));
    calculate();
  } else if('step' in d)stepTo(Number(d.step));
  else if(d.walk)stepTo(flow.position+Number(d.walk));
  else switch(el.id){
    case 'find-open':find();break;
    case 'about-open':$('about').showModal();break;
    case 'dir-open':directory();break;
    case 'theme':theme(true);break;
    case 'less':zoom=Math.max(1,zoom-1);scaleScore();break;
    case 'more':zoom=Math.min(5,zoom+1);scaleScore();break;
    case 'fit':zoom=1;scaleScore();break;
    case 'copy-code':copyCode();break;
    case 'reset-fields':memory.delete(memoryKey(scenario));render(false);$('reset-fields').focus({preventScroll:true});break;
    case 'reset-replay':Object.assign(flow,{first:60,second:60,route:3,position:0});codePage('flow');$('reset-replay').focus({preventScroll:true});break;
  }
}
function keyEvents(e){
  if(e.isComposing||e.metaKey||e.ctrlKey||e.altKey)return;
  if($('finder').open){
    if(e.key==='Escape'){e.preventDefault();$('finder').close();return;}
    if(['ArrowDown','ArrowUp'].includes(e.key)){e.preventDefault();focusMatch(e.key==='ArrowDown'?1:-1);}
    return;
  }
  if(e.target.closest('input,select,textarea,pre'))return;
  const step=e.key==='ArrowRight'?1:e.key==='ArrowLeft'?-1:0;
  if(sheet.open){
    const item=stack.at(-1);
    if(e.key==='Backspace'){e.preventDefault();backTo(stack.length-2);}
    if(step && item.type==='article'&&entries[item.value+step]){e.preventDefault();openSide('article',item.value+step);}
    return;
  }
  if(document.querySelector('dialog[open]'))return;
  if(e.key==='/'){e.preventDefault();find();return;}
  if(step){
    if(view==='rust'&&$('doc-range')){e.preventDefault();apiSelect(current.id+step);}
    else if(view==='score') {e.preventDefault();chooseColumn(Math.min(160,Math.max(1,scoreId+step)));}
    else if(view==='code'&&key==='flow') {e.preventDefault();stepTo(flow.position+step);}
    else if(view!=='rust'&&current&&entries[current.id+step]){e.preventDefault();navigate(path(view,current.id+step));}
  }
}
function bind(){
  sheet.addEventListener('close',()=>{if(!sheet.open)stack.length=0;});
  $('query').oninput=showMatches;
  $('find-form').onsubmit=e=>{e.preventDefault();focusMatch(0,true);};
  document.addEventListener('click',handleClick);
  document.addEventListener('keydown',keyEvents);
  main.addEventListener('change',e=>{
    const t=e.target;
    if(t.dataset.select==='rust'){
      navigate(path('rust',key)+'/'+t.value,false);
      main.querySelector('[data-select=rust]').focus({preventScroll:true});
    }else if(t.dataset.select)navigate(path(t.dataset.select,t.value));
    if(t.id==='doc-item')navigate(t.value==='flow'?'#code/flow':apiLink(t.value));
    if(t.id==='doc-range')rememberApiUrl();
    if(t.id==='doc-article')apiSelect(Number(t.value));
    if(t.id==='doc-actor'){docState.actor=t.value;updateQuery();}
    if(t.id==='part-filter'){Object.assign(actorFilters.get(key),{kind:'',chapter:t.value});filterRows();}
    if(t.id==='route'){flow.position=0;drawReplay();}
  });
  main.addEventListener('input',e=>{
    const el=e.target;
    if(el.id==='doc-range')apiSelect(Number(el.value),false);
    else if(el.closest('.controls'))calculate();
    else if(el.id==='walk')stepTo(Number(el.value));
    else if(el.id==='ruler')chooseColumn(el.value);
    else if(el.id==='votes0'||el.id==='votes1')drawReplay();
  });
  main.addEventListener('pointermove',e=>{
    if(view==='score'&&e.target.closest('.track,.numbers')){
      const col=columnAt(e);cursorFor($('hover-col'),col);scoreStatus(col);
    }
  });
  main.addEventListener('pointerout',e=>{
    if(e.target.closest('.node'))traceNode();
    if(e.target.closest('.track,.numbers')&&$('hover-col')){$('hover-col').hidden=true;scoreStatus(scoreId);}
  });
  main.addEventListener('pointerover',e=>{
    const node=e.target.closest('.node');
    if(node)traceNode(node.dataset.node);
  });
  window.addEventListener('hashchange',()=>render());
}
try{
  boot();indexBook();bind();theme();render();
}catch(error){
  console.error(error);
  mount(main, '<h1>无法载入图谱</h1><p>请使用支持 WebAssembly 的浏览器打开完整文件，或在源码目录运行 cargo run -- rust 27。</p>');
}
