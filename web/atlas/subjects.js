// 西至东的天际线意象。屋顶、山线和海面均以独立矢量图元绘制。
function harbour(){
  const boxes=(coords,spacing=4)=>coords.map(([x,w,h],i)=>{
    const base=145-h;
    let windows='';
    for(let y=base+4;y<144;y+=spacing) windows+='M'+(x+1)+' '+y+'h'+(w-2);
    return `<g><path d="M${x} 145v-${h}h${w}v${h}" fill="var(--paper)"/><path opacity=".5" d="${windows}"/><path d="M${x+w*.74} ${base}v${h}" stroke-width="${i%2?2:1.2}"/></g>`;
  }).join('');
  const rear=[[48,15,12],[70,11,24],[91,21,36],[104,11,30],[125,12,46],[138,11,52],[151,20,42],[176,9,36],[172,23,57],[202,23,46],[234,13,51],[247,16,59],[266,21,42],[289,15,80],[306,16,62],[328,19,57],[347,15,76],[370,10,70],[387,21,40],[396,20,61],[420,12,36],[432,19,47],[445,17,36],[472,22,45],[500,22,38],[527,16,66],[552,20,47],[575,18,29],[585,17,23],[614,12,12]];
  const front=[[77,26,13],[114,18,20],[131,8,12],[143,26,23],[169,12,12],[184,24,24],[232,24,31],[258,10,16],[273,21,30],[302,15,15],[320,17,33],[362,19,20],[378,18,33],[436,31,24],[473,18,28],[501,19,12],[531,27,22],[573,20,17]];
  return `<svg class="harbour" viewBox="0 0 650 180" aria-hidden="true" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-width="1.05">
    <defs>
      <pattern id="hatch" width="3" height="3" patternUnits="userSpaceOnUse"><path d="M1 0v3" stroke="currentColor" opacity=".44" stroke-width=".7"/></pattern>
      <linearGradient id="fade"><stop stop-color="white" stop-opacity="0"/><stop offset=".2" stop-color="white"/><stop offset=".88" stop-color="white"/><stop offset="1" stop-color="white" stop-opacity=".2"/></linearGradient>
      <mask id="edge"><path d="M0 0h650v180H0z" fill="url(#fade)" stroke="none"/></mask>
    </defs>
    <g mask="url(#edge)">
      <g opacity=".28" stroke-width="1">
        <path d="M0 123 45 104 83 107 143 80 164 81 198 70 216 73 238 63 255 70 284 67 318 86 363 61 407 68 433 55 452 51 481 61 513 76 536 66 578 82 604 85 651 106"/>
        <path d="m5 129 92-25 20 2 42-10 68-1 39-15 27 2 22-5 18 4 55-6 17-6 23 4 20-7 16 6 25-2 84 28 18-2 62 18"/>
        <path d="m369 37 25-4m-15-1 32-4M96 75l26-3m5 0 30-4m370-29 43-4"/>
      </g>
      <g opacity=".43" stroke-width=".85">${boxes(rear,4.5)}</g>
      <g fill="var(--paper)">
        <path d="M202 145V70q1-32 7-44v-5h17v5q7 12 7 44v75z"/><path d="M207 145V51l5-28v122m6 0V21m5 124V23l5 28v94M202 64h31m-31 28h31m-31 28h31M210 28h15" fill="url(#hatch)"/>
        <path d="M202 145V69q1-32 7-43v-5h17v5q7 12 7 44v75z" fill="url(#hatch)"/>
        <path d="M268 145V71h17v74Zm2-74v-4h13v4m-12 2v72m4-72v72m6-72v72m-10-55h13m-13 21h13"/>
        <path d="M324 144V83l16-19V39l17 23v82z"/><path d="M324 144V83l16-19V39l17 23v82z" fill="url(#hatch)"/>
        <path d="M340 39V12m6 35V21m-6 43v80m-16-61 33 36-23 26m23-84-33 40 32 36m1-55-33 37 23 25m-23-8 33-36-17-18" fill="none" stroke-width="1.4"/>
        <path d="M396 145V71l17-27 15 27v74zm17-101V17m0 28v100m-17-70h32m-32 39h32M401 73v72m22-72v72"/>
        <path d="M396 145V71l17-27 15 27v74z" fill="url(#hatch)"/>
        <path d="M456 145V82l17-3 5 2v64zM462 82v63m6-65v65m5-66v66"/>
        <path d="M502 145V82l5-13h20l4 13v63zm5-76 6-4h9l5 4m-17 3v72m6-72v72m7-72v72"/>
      </g>
      <g opacity=".87" stroke-width=".85">${boxes(front,4)}</g>
      <path d="M32 145h607m-560 3h224m28 0h260" stroke-width="1.4"/>
      <path opacity=".55" d="M54 151h80m23 1h31m10-1h38m27 0h49m10 0h55m11 0h26m87 0h81m-457 5h97m19 0h31m-79 4h40m-22 4h29m39-4h72m-30-4h27m30 0h66m51 0h41m21-1h54m-271 6h65m-34 4h94m-45 5h43m35-6h27m-6-4h82m-460 5h28m64 0h54m-33 5h19m53-1h35m-7 4h28"/>
      <g transform="translate(436 121)" fill="var(--red)" stroke="var(--red)" stroke-width=".9">
        <path d="M18 0v33M30 9v22" fill="none"/>
        <path d="M16 4 6 9 4 16l-1 8 13 2zm12 9-7-4v17l7 1z" opacity=".85"/>
        <path d="M0 30q17 4 37-2l-5 7H6z"/>
        <path d="M4 17l12 2M8 11l8 3m6 3 6 2" fill="none" stroke="var(--paper)" stroke-width=".8"/>
      </g>
    </g></svg>`;
}

const leadActors=['立法会','行政长官','特区政府','法院','香港居民','香港特区','中央人民政府','全国人大常委会'];
const intros={
  '立法会':[66,'香港特别行政区的立法机关'],
  '行政长官':[43,'香港特别行政区首长，代表香港特别行政区'],
  '特区政府':[59,'香港特别行政区的行政机关'],
  '法院':[80,'各级法院行使香港特别行政区的审判权'],
  '香港居民':[24,'包括永久性居民和非永久性居民'],
  '香港特区':[12,'享有高度自治权，直辖于中央人民政府'],
  '中央人民政府':[13,'管理与香港特别行政区有关的外交事务'],
  '全国人大常委会':[158,'行使基本法解释权']
};
const groupNames=['选举委员会选举','功能团体选举','分区直接选举'];
const actorFilters=new Map();
const provisions=rows=>uniq(rows.map(x=>x.p));
function directory(){
  const names=[...people.keys()].sort((a,b)=>people.get(b).length-people.get(a).length);
  $('all-actors').innerHTML=`<p>共 ${names.length} 个主体，按所涉规范数排列。</p><div>${names.map(who=>
    `<a href="${path('people',who)}"${selected(who,key)}><span>${esc(who)}</span><small>${people.get(who).length}</small></a>`).join('')}</div>`;
  $('directory').showModal();
}
function personDetail(who){
  const rows=people.get(who), items=provisions(rows);
  return `<div class="subject-detail"><span class="eyebrow">主体索引</span>
    <h2 id="sheet-heading">${esc(who)}</h2><p>涉及 ${items.length} 个条目，共 ${rows.length} 项规范。</p>
    ${items.map(p=>{
      const matched=rows.filter(r=>r.p===p);
      return articleRow(p,matched.map(r=>r.i).join(','),matched[0].text);
    }).join('')}</div>`;
}
function chamber(){
  const [a,b,c]=data.seats;
  const dots=seatLayout().map(({r,angle},i)=>{
    const group=i<a?0:i<a+b?1:2;
    const x=126-r*Math.cos(angle)+(group-1)*2.8,y=125-r*Math.sin(angle);
    return `<circle class="group-${group}" cx="${x.toFixed(2)}" cy="${y.toFixed(2)}" r="4.9"/>`;
  }).join('');
  return `<section class="chamber">
    <div class="subhead"><h2>议席构成</h2>${ref(162)}</div>
    <svg viewBox="0 0 252 130" class="chamber-plot" role="img" aria-label="立法会三类议席，共${a+b+c}席">${dots}
      <text x="126" y="105" text-anchor="middle" class="seat-count">${a+b+c}</text><text x="126" y="123" text-anchor="middle" class="seat-label">共计席位</text></svg>
    <div class="group-legend">${groupNames.map((name,i)=>`<button data-article="162" data-focus="${i+1}" data-group="${i}"><i class="group-${i}"></i>${name}<strong>${data.seats[i]}</strong> 席${icon('chevron')}</button>`).join('')}</div>
    <a class="primary run-vote" href="#lab/government">${icon('sliders')}试算立法会表决${icon('arrow')}</a>
    </section>`;
}
function distribution(rows){
  const freq=shortChapters.map((_,i)=>count(rows,r=>part(r.p)===i));
  const max=Math.max(...freq);
  return `<section class="distribution"><div class="subhead"><h2>章节分布</h2><span>规范数</span></div>
    ${freq.map((n,i)=>!n?'':`<button data-dist="${i}"><span>${shortChapters[i]}</span><i style="--w:${n*100/max}%"></i><strong>${n}</strong></button>`).join('')}
    <a href="#score/${rows.find(r=>r.p.chapter)?.p.id||1}" class="inline-link">查看全书总谱 ${icon('arrow')}</a></section>`;
}
function subjectPage(who){
  const rows=people.get(who), items=provisions(rows), klass=uniq(rows.map(r=>r.kind));
  const co=uniq(items.flatMap(p=>p.clauses.map(c=>c[0]))).filter(w=>w!==who);
  const rules=data.scenarios.filter(s=>items.some(p=>s.sources.includes(p.id)));
  const [idx,tagline]=Object.hasOwn(intros,who)?intros[who]:[rows[0].p.id,rows[0].p.title];
  const actors=leadActors.includes(who)?leadActors:[who,...leadActors.slice(0,6)];
  main.innerHTML=`<nav class="subject-rail" aria-label="选择主体">
    <div class="subject-strip">${actors.map(a=>`<a href="${path('people',a)}"${selected(a,who)}>${esc(a)}</a>`).join('')}</div>
    <button id="dir-open" aria-label="全部主体">${icon('grid')}<span>全部主体</span> <small>${people.size}</small></button></nav>
    <div class="subject-mast">
      <div class="identity"><h1 class="${who.length>5?'long-name':''}">${esc(who)}</h1>
        <p>${esc(tagline)}<span>${ref(idx)}</span></p>
        <div class="tally"><span><b>${items.length}</b> 个条目</span><span><b>${rows.length}</b> 项规范</span><span><b>${rules.length}</b> 个关联演算</span></div></div>
      ${harbour()}</div>
    <div class="profile">
      <aside class="profile-side">
        ${who==='立法会'?chamber():distribution(rows)}
        ${co.length?`<section class="co"><h3>同条主体</h3><div class="people-links">${co.map(person).join('')}</div></section>`:''}
        ${rules.length?`<section class="co"><h3>关联演算</h3>${ruleRows(rules)}</section>`:''}
      </aside>
      <section class="profile-list">
        <div class="subhead"><h2>相关条文</h2><label class="sort">${icon('stack')}<select id="part-filter" aria-label="筛选章节">
          <option value="">全部篇章</option>${uniq(items.map(part)).map(i=>`<option value="${i}">${i>0&&i<10?'第'+han[i]+'章 · ':''}${shortChapters[i]}</option>`).join('')}</select>${icon('chevron','down')}</label></div>
        <div class="filters">${['',...klass].map(k=>`<button data-kind="${esc(k)}">${esc(k||'全部')}<small>${k?count(rows,r=>r.kind===k):rows.length}</small></button>`).join('')}</div>
        <div id="subject-entries"></div>
      </section>
    </div>`;
  const strip=main.querySelector('.subject-strip');
  const chosen=strip.querySelector('[aria-current]');
  strip.scrollLeft=chosen.offsetLeft-(strip.clientWidth-chosen.offsetWidth)/2;
  if(!actorFilters.has(who))actorFilters.set(who,{kind:'',chapter:''});
  filterRows();
}
function filterRows(){
  const filter=actorFilters.get(key);
  $('part-filter').value=filter.chapter;
  const rows=people.get(key).filter(r=>!filter.chapter || String(part(r.p))===filter.chapter);
  for(const b of main.querySelectorAll('[data-kind]')) {
    b.setAttribute('aria-pressed',String(b.dataset.kind===filter.kind));
    const n=b.dataset.kind?count(rows,r=>r.kind===b.dataset.kind):rows.length;
    b.querySelector('small').textContent=n;
    b.disabled=n===0;
  }
  const matching=rows.filter(r=>!filter.kind||r.kind===filter.kind);
  $('subject-entries').innerHTML=provisions(matching).map(p=>{
    const parts=matching.filter(r=>r.p===p);
    return `<div class="digest">
      <button class="digest-title" data-article="${p.id}" data-focus="${parts.map(r=>r.i).join(',')}"><span class="n">${p.label}</span>
      <b>${esc(p.title)}</b>${icon('chevron')}</button>
      ${parts.map(r=>`<button class="digest-line" data-article="${p.id}" data-focus="${r.i}"><span>${r.kind}</span><p>${esc(r.text)}。</p></button>`).join('')}</div>`;
  }).join('');
  for(const b of main.querySelectorAll('[data-dist]')) b.setAttribute('aria-pressed',String(b.dataset.dist===filter.chapter));
}
