// 演算和源码对照都通过 shared.js 调用 Rust。页面不自行计算法定门槛。
function scenarioSelect(s,dest){
  return `<label class="select-wrap"><select data-select="${dest}" aria-label="选择演算场景">${groups.map(([g,items])=>
    `<optgroup label="${esc(g)}">${items.map(id=>`<option value="${id}" ${id===s.id?'selected':''}>${esc(byName[id].title)}</option>`).join('')}</optgroup>`
  ).join('')}</select>${icon('chevron','down')}</label>`;
}
function citations(s){
  return `<div class="links basis"><span>条文依据</span>${s.sources.map(n=>ref(n)).join('')}</div><p class="note">${esc(s.note)}</p>`;
}
function resetButton(){
  return `<button class="text-action" id="reset-fields">${icon('reset')}重置</button>`;
}
function calculation(s){
  scenario=s;
  const choice=groups.find(([_,items])=>items.includes(s.id));
  const left=groups.map(group=>`<details ${choice===group?'open':''}>
    <summary>${esc(group[0])}<small>${group[1].length}</small>${icon('chevron')}</summary>
    <div>${group[1].map(id=>`<a href="#lab/${id}"${selected(id,s.id)}>${esc(byName[id].title)}</a>`).join('')}</div></details>`).join('');
  mount(main, `<div class="lab">
    <aside class="rule-index sticky"><div class="subhead"><h2>演算目录</h2><span>${data.scenarios.length} 个场景</span></div>${left}</aside>
    <div class="mobile-select">${scenarioSelect(s,'lab')}</div>
    <section class="experiment">
      <div class="lab-title"><h1>${paired(s)?'立法会普通表决':esc(s.title)}</h1>${resetButton()}</div>
      ${paired(s)?'<p class="question">同样的票数，换一种提案方式，结果会怎样？</p>':''}
      <div class="work"><div class="controls">${inputControls(s)}</div>
        <div class="output"><div class="subhead"><h2>演算结果</h2><span>Rust · Wasm</span></div>
          <div id="result" role="status" aria-live="polite"></div>
          ${paired(s)?'<div id="contrast"></div>':''}
          ${citations(s)}
          <div class="actions"><a href="#code/${s.id}">${icon('code')}对照函数</a>
          ${['repass','dispute','dissolve'].includes(s.id)?`<a href="#code/flow">${icon('play')}逐步回放法案</a>`:''}
          <a href="reader.html#${s.sources[0]}/${s.id}">${icon('book')}研读本</a></div>
        </div>
      </div>
      <h3 class="section-head">依据条文</h3><div class="related">${s.sources.map(id=>articleRow(entries[id])).join('')}</div>
    </section></div>`);
  if(paired(s)) $('result').addEventListener('computed',e=>{
    const {values,report}=e.detail;
    const other=s.id==='government'?byName.member:byName.government;
    const next=report.error?null:read(rust.evaluate(other.idx,values.length,...values));
    mount($('contrast'), next?`<button data-rule="${other.id}"><span>同票数 · ${other.title}</span><b>${esc(next.summary)} ${icon('arrow')}</b></button>`:'');
  });
  calculate();
}
function showSource(text,file,line) {
  activeCode=text;
  const rows=text.split('\n').map((s,i)=>`<span class="code-line" data-line="${line+i}">${highlighted(s)||' '}</span>`).join('');
  return `<section class="source-box"><div class="codebar">${outside(source(file,line),esc(file)+' · L'+line)}
    <button id="copy-code" class="text-action">${icon('copy')}复制</button></div>
    <pre tabindex="0" id="rust-code" aria-label="Rust 源代码">${rows}</pre></section>`;
}
function focusLine(index){
  const block=$('rust-code'), line=block.children[index];
  block.querySelector('.marked')?.classList.remove('marked');
  if(!line) return;
  line.classList.add('marked');
  const y=line.getBoundingClientRect().top-block.getBoundingClientRect().top;
  if(y<45||y>block.clientHeight-75)block.scrollTop+=y-block.clientHeight*.38;
}
function codePage(id){
  const p=objectAt(id);
  const s=Object.hasOwn(byName,id)?byName[id]:null;
  const options=[['flow','法案回放'],[p?.id??s?.sources[0]??75,'条文定义'],[s?.id??(p&&preferred(p)?.id)??'government','演算函数']];
  const top=`<div class="code-menu"><div class="code-links"><a class="text-action" href="${s?'#rust/Scenario/'+s.id:apiLink(p?'Provision':'Bill',p?.id??49)}">${icon('chevron','back')}Rust</a><div class="segments">${options.map(([target,label])=>`<a href="#code/${target}"${selected(String(target),id)}>${label}</a>`).join('')}</div></div>
    ${p?articleSelect(p,'code'):s?scenarioSelect(s,'code'):'<span>第 49、50、52、70、76 条</span>'}</div>`;
  const file=p?p.file:sourceRefs[s?.id??'apply'][0];
  const line=p?p.line:sourceRefs[s?.id??'apply'][1];
  const text=p?p.rust:decoder.decode(bytes(functions[s?.id??'apply']));
  const panel=p?codeArticle(p):s?codeExperiment(s):replayControls();
  mount(main, top+`<div class="code-grid">${showSource(text,file,line)}<section class="explain">${panel}</section></div>`);
  if(p) {
    $('excerpt').onpointerover=e=>{
      const row=e.target.closest('[data-focus]');
      if(row)focusLine(Number(row.dataset.focus)+1);
    };
    $('excerpt').onfocusin=$('excerpt').onpointerover;
    $('code-ruler').oninput=e=>{
      const item=entries[Number(e.target.value)];
      writeLabel($('code-pos'), item.label+' · '+item.title);
      replaceView($('rust-code').parentElement, showSource(item.rust,item.file,item.line));
      mount($('excerpt'), definition(item));
      replaceView(main.querySelector('.explain .pager'), pager(item,false,'code'));
      const tabs=main.querySelectorAll('.code-menu .segments a');
      tabs[1].href=path('code',item.id);
      tabs[2].href=path('code',preferred(item)?.id??'government');
      main.querySelector('select[data-select="code"]').value=item.id;
      remember('code',String(item.id));
    };
  }
  else if(s) {scenario=s; calculate();}
  else drawReplay();
}
function definition(p) {
  return `<h1>${ref(p.id,p.label+'　'+p.title)}</h1>${p.clauses.map(([who,kind,text],i)=>`<button data-article="${p.id}" data-focus="${i}">
    <span>${esc(who)}　·　${esc(kind)}</span><p>${esc(text)}。</p></button>`).join('')}
    <div class="actions"><a href="#article/${p.id}">${icon('book')}整页阅读</a>${p.related.length?`<a href="#links/${p.id}">${icon('network')}关联图</a>`:''}</div>`;
}
function codeArticle(p){
  return `<div class="subhead"><h2>条文定义</h2>${pager(p,false,'code')}</div>
    <div class="slider"><span id="code-pos">${p.label} · ${esc(p.title)}</span><input id="code-ruler" type="range" min="0" max="163" value="${p.id}" aria-label="按条号查看宏定义"></div>
    <div id="excerpt">${definition(p)}</div>
    <p class="note">宏调用由 Rust 在编译时生成展示文本。上方行号对应源文件中的宏调用起点。展开转述可读相关条文。</p>`;
}
function codeExperiment(s){
  return `<div class="subhead"><h1>${esc(s.title)}</h1>${resetButton()}</div>
    <div class="controls">${inputControls(s)}</div><div id="result" role="status" aria-live="polite"></div>
    ${citations(s)}<div class="actions"><a href="#lab/${s.id}">${icon('sliders')}整页演算</a>${outside(source(...sourceRefs[s.id]),'GitHub 源码')}</div>`;
}

// 每一个步骤均来自 Rust 对事件的实际处理。这里仅负责中文标签与源码定位。
const stages={
  Passed:['立法会已通过法案',76,'let next = match'],
  Returned:['行政长官发回重议',49,'Event::Return'],
  Repassed:['原立法会再次通过',49,'Event::Repass'],
  Dissolved:['行政长官选择解散立法会',50,'Event::Dissolve'],
  NewCouncil:['三个月内重选立法会',70,'Event::Reelect'],
  RepassedAfterElection:['新一届立法会再通过原案',52,'RepassedAfterElection'],
  ResignationRequired:['仍拒绝签署，触发辞职条件',52,'Event::RefuseAgain'],
  SignedAndPublished:['签署并公布',76,'Event::SignAndPublish']
};
const flow={first:60,second:60,route:3,position:0};
function replayControls(){
  const routes=['通过后签署','重议后签署','重选再通过后签署','重选再通过后仍拒签'];
  return `<div class="subhead"><h1>一项法案的去向</h1><button id="reset-replay" class="text-action">${icon('reset')}重置</button></div>
    <p class="note">从立法会通过一项普通法案开始。可拖动进度查看每一步的状态，也可改变票数或选择另一条路径。</p>
    <label class="select-wrap"><select id="route" aria-label="选择法案路径">${routes.map((r,i)=>`<option value="${i}" ${i===flow.route?'selected':''}>${r}</option>`).join('')}</select>${icon('chevron','down')}</label>
    ${['原立法会重议','重选后表决'].map((name,i)=>`<label class="ballot-slider"><span>${name}<output id="count${i}"></output></span><input id="votes${i}" type="range" min="0" max="${data.seats.reduce((a,b)=>a+b)}" value="${i?flow.second:flow.first}" aria-label="${name}赞成票"></label>`).join('')}
    <div id="steps"></div><div class="walk"><button data-walk="-1" aria-label="上一步">${icon('chevron','back')}</button>
      <input type="range" min="0" max="6" id="walk" aria-label="回放步骤"><button data-walk="1" aria-label="下一步">${icon('chevron')}</button></div>
    <div id="step-now" role="status"></div><p id="halt"></p>
    <p class="note">假定两届均按全体 90 席计算。选择发回、解散或重选时，假定时限、协商、征询意见等其他前提已经满足。解散是本例中的选择。</p>
    <div class="actions"><a href="#lab/dispute">${icon('sliders')}核对重议条件</a><a href="#links/49">${icon('network')}相关条文</a></div>`;
}
let historySteps=[];
function drawReplay(){
  flow.route=Number($('route').value);
  flow.first=Number($('votes0').value);flow.second=Number($('votes1').value);
  [flow.first,flow.second].forEach((v,i)=>{
    writeLabel($('count'+i), v+' 票赞成');
    $('votes'+i).parentElement.hidden=flow.route<i+1;
  });
  const {steps,stopped,error}=read(rust.replay(flow.first,flow.second,flow.route));
  historySteps=steps||[];
  writeLabel($('halt'), error||stopped||'');
  $('halt').hidden=!error&&!stopped;
  mount($('steps'), historySteps.map((name,i)=>`<button data-step="${i}"><i>${i+1}</i><span>${stages[name][0]}</span><small>第${stages[name][1]}条</small></button>`).join(''));
  $('walk').max=historySteps.length-1;
  stepTo(flow.position);
}
function stepTo(index){
  if(!historySteps.length)return;
  flow.position=Math.min(historySteps.length-1,Math.max(0,index));
  const name=historySteps[flow.position], [title,id,needle]=stages[name];
  $('walk').value=flow.position;
  for(const b of $('steps').children)b.setAttribute('aria-pressed',String(Number(b.dataset.step)===flow.position));
  for(const b of main.querySelectorAll('[data-walk]'))b.disabled=flow.position+Number(b.dataset.walk)<0||flow.position+Number(b.dataset.walk)>=historySteps.length;
  mount($('step-now'), `<code>Stage::${name}</code>${ref(id,entries[id].label+' '+iconText(title))}`);
  const lines=activeCode.split('\n');
  const match=name==='RepassedAfterElection'?lines.findIndex(s=>s.trim()===name):lines.findIndex(s=>s.includes(needle));
  focusLine(match);
}
function iconText(title){return title.length>13?'查看依据':title;}
