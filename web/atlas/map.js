// 方向来自条文宏的第三个参数。互相关联的两条会同时出现于两侧。
const tours=[
  ['法案重议',[49,50,70,52,76]],
  ['表决程序',[68,74,75,162,76]],
  ['居民身份',[24,26,31,154]],
  ['权利保障',[4,27,39,41]],
  ['司法与解释',[19,82,85,158]],
  ['土地契约',[7,120,121,122,123]],
  ['法律承接',[8,11,18,160]]
];
let tour=0;
function graph(p,reset=true){
  if(reset&&!tours[tour]?.[1].includes(p.id)) tour=tours.findIndex(t=>t[1].includes(p.id));
  const incoming=entries.filter(q=>q.links.includes(p.id));
  const outgoing=p.links.map(n=>entries[n]);
  function side(list,dir){
    return `<section class="nodes ${dir}"><h2>${dir==='from'?'指向本条':'本条指向'}<small>${list.length}</small></h2>
      <div class="node-list">${list.map(q=>`<div class="node" data-node="${q.id}">
       ${articleRow(q)}<a href="#links/${q.id}" aria-label="以${q.label}为中心" title="以${q.label}为中心">${icon('network')}</a></div>`).join('')||'<p class="empty">未标注关联</p>'}</div></section>`;
  }
  const trail=tour===-1?[]:tours[tour][1];
  main.innerHTML=pageTitle('条文关联','连线包括原文引用和编辑整理的延伸阅读。点条目可读转述，点连线图标可更换中心。',articleSelect(p,'links'))+
    `<div class="tour-menu">${tours.map(([name],i)=>`<button data-tour="${i}"${pressed(tour===i)}>${name}</button>`).join('')}</div>
    ${trail.length?`<nav class="tour" aria-label="主题选读">${trail.map(n=>`<a href="#links/${n}"${selected(n,p.id)}>${entries[n].label}</a>`).join(icon('chevron'))}</nav>`:''}
    <div class="graph" id="graph">
      <svg id="curves" aria-hidden="true"></svg>
      ${side(incoming,'from')}
      <section class="center-node">
        <button data-article="${p.id}"><span>${p.han}</span><h2>${esc(p.title)}</h2><p><span class="speaker">${esc(p.clauses[0][0])}</span>${esc(p.clauses[0][2])}。</p>
          <b>查阅条文 ${icon('arrow')}</b></button>
        <div class="people-links">${uniq(p.clauses.map(c=>c[0])).map(person).join('')}</div>
      </section>
      ${side(outgoing,'to')}
    </div>
    <div class="graph-foot"><span>${p.label}与 ${p.related.length} 个条目相连，双向关联会在两侧分别列出。</span>
      ${preferred(p)?`<a class="inline-link" href="#lab/${preferred(p).id}">${preferred(p).title} ${icon('arrow')}</a>`:''}</div>`;
  graphObserver.observe($('graph'));
  drawGraph();
}
function drawGraph(){
  if(!$('graph'))return;
  const bounds=$('graph').getBoundingClientRect(), focus=main.querySelector('.center-node').getBoundingClientRect();
  const cy=focus.top-bounds.top+focus.height/2;
  const paths=[...main.querySelectorAll('.node')].map(el=>{
    const left=el.closest('.from'), b=el.getBoundingClientRect();
    const y=b.top-bounds.top+b.height/2;
    const x1=(left?b.right:focus.right)-bounds.left, x2=(left?focus.left:b.left)-bounds.left;
    const y1=left?y:cy, y2=left?cy:y;
    const mid=(x1+x2)/2;
    return `<g data-edge="${el.dataset.node}"><path d="M${x1} ${y1}C${mid+4} ${y1},${mid-4} ${y2},${x2} ${y2}"/>
      <circle r="2.4" cx="${left?x1:x2}" cy="${y}"/></g>`;
  });
  $('curves').innerHTML=paths.join('');
}
const graphObserver=new ResizeObserver(drawGraph);
function traceNode(id){
  main.querySelectorAll('[data-node],[data-edge]').forEach(el=>el.classList.toggle('traced',
    !!id && (el.dataset.node===id || el.dataset.edge===id)));
}

let scoreMode='kind', zoom=1, scoreId=75;
const bodyEntries=()=>entries.slice(1,161);
function scorePage(p) {
  scoreId=p.id;
  main.innerHTML=pageTitle('全书总谱','一列一条，颜色越深，标注的规范越多。选择任意一列可查阅条文，点色块可定位对应段落。',
    `<div class="segments"><button data-score-mode="kind">规范性质</button><button data-score-mode="who">主体</button></div>`)+
    `<div class="score-actions">
      <div class="zoom"><button id="less" aria-label="缩小总谱">−</button><button id="fit" title="恢复全览">全览</button><button id="more" aria-label="放大总谱">+</button></div>
      <div class="score-key"><i></i>1 项 <i></i>2 项 <i></i>3 项以上</div>
      <span id="score-pos" role="status"></span>
    </div>
    <div class="score-width" id="score-width">
      <div id="score" tabindex="0" role="region" aria-label="全书条文分布，使用左右键逐条移动"></div>
    </div>
    <div class="scrub"><span>第 1 条</span><input id="ruler" type="range" min="1" max="160" value="${p.id}" aria-label="选择总谱中的条文"><span>第 160 条</span></div>
    <div id="inspection"></div>`;
  drawScore();
  scoreObserver.observe($('score-width'));
}
function drawScore(){
  const sourceMap=scoreMode==='kind'?kinds:people;
  const rows=[...sourceMap].map(([label,all])=>[label,all.filter(r=>r.p.chapter)])
    .filter(pair=>pair[1].length).sort((a,b)=>b[1].length-a[1].length);
  for(const b of main.querySelectorAll('[data-score-mode]')) b.setAttribute('aria-pressed',String(b.dataset.scoreMode===scoreMode));
  const band=chapters.slice(1,10).map((list,i)=>`<button style="width:calc(var(--cell)*${list.length})" data-pick="${list[0].id}" title="第${han[i+1]}章 · ${esc(data.chapters[i])}" aria-label="第${han[i+1]}章 · ${esc(data.chapters[i])}">${han[i+1]}<span> ${shortChapters[i+1]}</span></button>`).join('');
  const numbers=bodyEntries().filter(p=>p.id===1||p.id%10===0).map(p=>`<span style="left:calc(var(--cell)*${p.id-1})">${p.id}</span>`).join('');
  const body=rows.map(([label,list])=>{
    const dots=provisions(list).map(p=>{
      const matches=list.filter(r=>r.p===p);
      const title=p.label+' · '+label+' · '+matches.length+' 项';
      return `<button class="dot level-${Math.min(matches.length,3)}" style="left:calc(var(--cell)*${p.id-1})" data-article="${p.id}" data-focus="${matches.map(r=>r.i).join(',')}" title="${esc(title)}" aria-label="${esc(title)}"></button>`;
    }).join('');
    return `<div class="score-row"><div class="axis-label">${scoreMode==='kind'?esc(label):person(label)}<small>${list.length}</small></div><div class="track">${dots}</div></div>`;
  }).join('');
  $('score').innerHTML=`<div class="matrix">
    <div class="axis-top"><div class="axis-label">${scoreMode==='kind'?'规范性质':'主体'}<small>项</small></div><div>
      <div class="band">${band}</div><div class="numbers">${numbers}</div></div></div>${body}
    <div id="cursor" aria-hidden="true"></div><div id="hover-col" aria-hidden="true" hidden></div>
    </div>`;
  scaleScore();
  chooseColumn(scoreId,false);
}
function scaleScore(){
  if(!$('score'))return;
  const box=$('score'), w=box.clientWidth-box.querySelector('.axis-label').offsetWidth;
  const cell=Math.max(1.2, (w-1)/160)*zoom;
  box.style.setProperty('--cell',cell+'px');
  box.querySelectorAll('.band button').forEach((b,i)=>{
    const space=chapters[i+1].length*cell;
    b.querySelector('span').hidden=space<26+shortChapters[i+1].length*12;
    b.style.fontSize=space<12?'0':'';
  });
  box.querySelectorAll('.numbers span').forEach(t=>{
    const spacing=cell<2.5?40:cell<4?20:10;
    t.hidden=Number(t.textContent)%spacing!==0 && t.textContent!=='1';
  });
  $('less').disabled=zoom<=1;
  $('more').disabled=zoom>=5;
  $('fit').textContent=zoom===1?'全览':zoom+'×';
  keepColumn();
}
const scoreObserver=new ResizeObserver(scaleScore);
function keepColumn(){
  const box=$('score'), cursor=$('cursor').getBoundingClientRect();
  const left=box.querySelector('.axis-label').getBoundingClientRect().right;
  const right=box.getBoundingClientRect().right;
  if(cursor.left<left||cursor.right>right)box.scrollLeft+=cursor.left-(left+right)/2;
}
function columnAt(e){
  const track=$('score').querySelector('.track').getBoundingClientRect();
  return Math.min(160,Math.max(1,1+Math.floor(160*(e.clientX-track.left)/track.width)));
}
function cursorFor(el,n){
  el.style.setProperty('--col',n-1);
  el.hidden=false;
}
function scoreStatus(n){
  const p=entries[n];
  $('score-pos').textContent=chapter(p)+'　'+p.label+' · '+p.title;
}
function chooseColumn(id,update=true){
  scoreId=Number(id);
  const p=entries[scoreId];
  cursorFor($('cursor'),scoreId);
  $('ruler').value=scoreId;
  $('hover-col').hidden=true;
  scoreStatus(scoreId);
  $('inspection').innerHTML=`<div><b>${chapter(p)} · ${shortChapters[p.chapter]}</b>
      <h2>${ref(p.id,p.label+'　'+p.title)}</h2>
      <div class="people-links">${uniq(p.clauses.map(c=>c[0])).map(person).join('')}</div></div>
    <div class="inspect-rows">${p.clauses.map(([who,kind,text],i)=>`<button data-article="${p.id}" data-focus="${i}"><span>${kind}</span><p>${esc(text)}。</p></button>`).join('')}</div>`;
  keepColumn();
  if(update) remember('score',String(scoreId));
}
