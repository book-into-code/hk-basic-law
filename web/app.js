/*SHARED*/
let mode='book', openChapter, sourceMode='article', codeOpen=true;
const link = (p, id) => '#'+p.id+(id?'/'+id:'');
function redirectRule(s) {
  const item = s.sources.includes(current.id) ? current : entries[s.sources[0]];
  navigate(link(item,s.id),true);
}
function navEntry(p) {
  return `<a class="nav-entry" href="#${p.id}"${selected(p.id,current.id)}><small>${p.label}</small><span>${escapeHTML(p.title)}</span></a>`;
}
function navScenario(s) {
  return `<button class="nav-entry" data-rule="${s.id}"${selected(s.id,scenario?.id)}><small>${entries[s.sources[0]].label}</small><span>${escapeHTML(s.title)}</span></button>`;
}
function renderRail() {
  const n = $('contents'), search = searchText($('search-box').value.trim());
  const terms = search.toLowerCase().split(/\s+/).filter(Boolean);
  const matches = words => terms.every(term=>words.toLowerCase().includes(term));
  const isBook = mode==='book';
  document.querySelectorAll('[data-mode]').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.mode===mode)));
  writeAttr($('search-box'), 'placeholder', isBook ? '条号或关键词' : '演算名称或条号');
  writeLabel($('nav-count'), isBook?'九章  ·  160 条  ·  三个附件':'共 '+data.scenarios.length+' 个演算示例');
  if(search) {
    const number = search.match(/^(?:第)?(\d+)(?:条)?$/);
    const exact = entries.find(p=>p.han===search || p.label===search ||
      (p.chapter && p.han.slice(1,-1)===search) || (p.id>160 && '附件'+(p.id-160)===search));
    const filtered = isBook ? entries.filter(p=>exact? p===exact :
      number ? p.id===Number(number[1]) && p.id>=1 && p.id<=160 :
      matches([p.label,p.han,p.title,...p.clauses.flat()].join(' '))) :
      data.scenarios.filter(s=>matches([s.title,s.id,...s.sources.flatMap(id=>[entries[id].han,entries[id].label])].join(' ')));
    mount(n, `<div class="nav-group">匹配 ${filtered.length} 项</div>` + filtered.map(isBook?navEntry:navScenario).join('')+
      (filtered.length?'':'<p class="empty">未找到匹配项。试试「表决」或「75」。</p>'));
    n.scrollTop = 0;
    return;
  }
  if(!isBook) {
    mount(n, groups.map(([title,items])=>`<div class="nav-group">${title}</div>${items.map(id=>navScenario(byName[id])).join('')}`).join(''));
    return;
  }
  let nav = `<a class="book-row front" href="#0"${selected(current.id,0)}>${icon('book')}<span>序言</span></a>`;
  data.chapters.forEach((title,i)=>{
    const chapter = i+1, open = openChapter===chapter;
    const articles = entries.filter(p=>p.chapter===chapter);
    const nums = articles.map(p=>`<a href="#${p.id}" title="${p.label}　${escapeHTML(p.title)}" aria-label="${p.label}　${escapeHTML(p.title)}"${selected(p.id,current.id)}>${p.id}</a>`).join('');
    nav += `<button class="book-row ${current.chapter===chapter?'is-current':''}" data-ch="${chapter}" aria-expanded="${open}"><small>第${han[chapter]}章</small><span>${escapeHTML(title)}</span>${icon('chevron',open?'down':'')}</button>`;
    if(open) nav+=`<div class="nums">${nums}</div>`;
  });
  mount(n, nav+'<div class="nav-group annex-label">附件</div>'+entries.slice(161).map(navEntry).join(''));
}

function renderCode() {
  if(!scenario) sourceMode='article';
  activeCode = sourceMode==='function' ? decoder.decode(bytes(functions[scenario.id])) : current.rust;
  mount($('code-tabs'), `${icon('code')}<button data-source="article" aria-pressed="${sourceMode==='article'}">条文定义</button>`+
    (scenario?`<button data-source="function" aria-pressed="${sourceMode==='function'}">演算函数</button>`:''));
  const [file,lineNo] = sourceMode==='function'?sourceRefs[scenario.id]:[current.file,current.line];
  mount($('code-location'),outside('/*REPOSITORY*//blob/main/'+file+'#L'+lineNo,file+':'+lineNo)+
    `<a href="index.html#rust/ClauseQuery/${current.id}">ClauseQuery ${icon('arrow')}</a>`);
  $('rust-code').innerHTML = activeCode.split('\n').map((line,i)=>`<span class="line" data-line="${lineNo+i}">${highlighted(line)||' '}</span>`).join('');
  $('rust-code').scrollTop = 0;
  showCode();
  $('code-box').classList.toggle('long',activeCode.split('\n').length>10);
}

function showCode() {
  $('code-content').hidden=!codeOpen;
  $('toggle-code').setAttribute('aria-expanded',String(codeOpen));
  writeAttr($('toggle-code'),'aria-label',codeOpen?'收起代码':'展开代码');
  writeAttr($('toggle-code'),'title',codeOpen?'收起代码':'展开代码');
}

function renderArticle() {
  const p = current;
  const crumb = p.chapter ? `第${han[p.chapter]}章　${escapeHTML(data.chapters[p.chapter-1])}`+
       (p.section?`<i>/</i>${escapeHTML(p.section)}`:''):'中华人民共和国香港特别行政区基本法';
  const pageLink = (num,prev) => {
    const entry = entries[num], label = prev?'上一条':'下一条';
    const glyph = icon('chevron',prev?'back':'');
    return entry ? `<a class="icon-button" title="${label} · ${entry.label} ${escapeHTML(entry.title)}" aria-label="${label}" href="#${num}">${glyph}</a>` :
      `<button class="icon-button" aria-label="${label}" disabled>${glyph}</button>`;
  };
  const clauses = p.clauses.map(([who,kind,text],i)=>`<div class="clause"><div class="role">${[161,162].includes(p.id)?`<small>${String(i+1).padStart(2,'0')}</small>`:''}<b>${escapeHTML(who)}</b><span>${escapeHTML(kind)}</span></div><p>${escapeHTML(text)}。</p></div>`).join('');
  const related = p.related.map(id=>{
    const item=entries[id];return `<a href="#${id}"><b>${item.label}</b><span>${escapeHTML(item.title)}</span>${icon('arrow')}</a>`;
  }).join('');
  const documents = p.instruments.map(([no,url])=>outside(url,'文件 '+no)).join('');
  mount($('article'), `
   <div class="crumbs"><span>${crumb}</span><div class="page-nav">${pageLink(p.id-1,true)}${pageLink(p.id+1,false)}</div></div>
   <h1><span>${p.han}</span>${escapeHTML(p.title)}</h1>
   <div class="code-box" id="code-box">
     <div class="code-head"><div id="code-tabs"></div>
       <button id="copy-code" class="plain" title="复制 Rust 代码" aria-label="复制 Rust 代码">${icon('copy')}<span>复制</span></button>
       <button id="toggle-code" aria-controls="code-content">${icon('chevron','down')}</button>
     </div>
     <div id="code-content">
       <pre id="rust-code" tabindex="0" aria-label="Rust 源代码"></pre>
       <div id="code-location"></div>
     </div>
   </div>
   <div class="section-label"><span>条文转述</span><i></i>${outside(p.url,'政府网站原文')}</div>
   <div class="clauses">${clauses}</div>
   <div class="section-label"><span>关联阅读</span><i></i></div>
   <div class="related">${related}</div>
   <footer><div class="source-links">政府网站　${languageLink(p.url,'简体','zh-Hans')} ${languageLink(p.url.replace('/sc/','/tc/'),'繁體','zh-Hant-HK')} ${outside(p.url.replace('/sc/','/en/'),'English')}</div>
     ${documents?`<div class="source-links">相关文件　${documents} ${p.id===163?outside(data.national,'在港实施清单'):''}</div>`:''}
     <p>${escapeHTML(data.notice)}</p>
   </footer>`);
  renderCode();
}
function selectMenu() {
  return `<div class="choose"><select id="choose-rule" aria-label="选择演算场景">${!scenario?'<option value="">选择一项演算…</option>':''}
    ${groups.map(([label,items])=>`<optgroup label="${label}">${items.filter(x=>x!=='member').map(id=>{
      const entry=byName[id], isThis = entry===scenario || (id==='government' && paired(scenario));
      return `<option value="${id}" ${isThis?'selected':''}>${id==='government'?'立法会普通表决':entry.title}</option>`;
    }).join('')}</optgroup>`).join('')}</select>${icon('chevron','down')}</div>`;
}

function renderPanel() {
  const box=$('panel'), p=current, s=scenario;
  writeLabel($('jump'), s?'演算':'索引');
  $('jump').insertAdjacentHTML('afterbegin',icon(s?'sliders':'book'));
  if(!s) {
    const same = entries.filter(q=>p.chapter && q.chapter===p.chapter && q.section===p.section);
    const topics = data.scenarios.filter(t=>t.sources.some(id=>p.related.includes(id))).slice(0,3);
    const name = p.section || (p.chapter ? '本章条文':'研读起点');
    const listing = same.length>1?same:[entries[1],entries[2],entries[5],entries[11],entries[18],entries[158],entries[159]];
    mount(box, `<div class="panel-title">${icon('book')}<h2>${escapeHTML(name)}</h2></div>
      <div class="section-index">${listing.map(navEntry).join('')}</div>
      <div class="panel-title other">${icon('sliders')}<h2>${topics.length?'关联演算':'探索演算'}</h2></div>
      ${topics.map(navScenario).join('')}${selectMenu()}
      <p class="footnote">本条以结构化转述呈现。选择演算后将转到相应条文。</p>`);
    return;
  }
  const basis=s.sources.map(id=>`<a href="${link(entries[id],s.id)}"${selected(current.id,id)}>${entries[id].label}</a>`).join('');
  mount(box, `<div class="panel-title">${icon('sliders')}<h2>规则演算</h2><button class="plain" id="reset-fields">${icon('reset')}重置</button></div>
    ${selectMenu()}
    <div class="controls">${inputControls(s)}</div>
    <div id="result" role="status" aria-live="polite"></div>
    <div class="basis"><span>依据</span>${basis}</div>
    <p class="footnote">${escapeHTML(s.note)}</p>`);
  calculate();
}

function toggleMenu(open) {
  document.body.classList.toggle('menu-open',open);
  $('shade').hidden = !open;
  $('menu-open').setAttribute('aria-expanded',String(open));
  const mobile=matchMedia('(max-width: 1050px)').matches;
  $('reading').inert=open && mobile;
  $('rail').inert=!open && mobile;
  if (open && mobile) $('menu-close').focus();
}
function jumpToPanel() {
  if(matchMedia('(max-width: 760px)').matches) $('panel').scrollIntoView({block:'start'});
  else $('panel').scrollTop=0;
}
function navigate(href, showPanel=false) {
  toggleMenu(false);
  if(location.hash!==href) {
    try { history.pushState(null,'',href); }
    catch(err) {
      // WebKit 会限制连续翻条时的短时历史写入次数。
      if(err.name!=='SecurityError') throw err;
      location.hash=href;
      return;
    }
  }
  render(showPanel);
}
function render(showPanel=false) {
  const match=location.hash.match(/^#(\d{1,3})(?:\/([a-z]+))?$/);
  const p=match && entries[Number(match[1])] || entries[27];
  const wanted=match && Object.hasOwn(byName,match[2]) ? byName[match[2]] : undefined;
  const s=wanted?.sources.includes(p.id)?wanted:preferred(p);
  displayEntry(p,s,showPanel);
}
function displayEntry(p,s,showPanel=false) {
  const articleChanged=p!==current;
  if(articleChanged) {
    openChapter=p.chapter;
    sourceMode='article';
  }
  current=p; scenario=s;
  writeAttr($('atlas-link'), 'href', 'index.html#article/'+p.id);
  pageName(`${p.label} · ${p.title}｜香港基本法 Rust 研读本`);
  renderRail();
  if(articleChanged) {
    renderArticle();
    window.scrollTo(0,0);
    $('article').scrollTop=0;
    $('panel').scrollTop=0;
    if(!$('search-box').value.trim()) {
      const row=$('contents').querySelector('[aria-current="page"]'), list=$('contents');
      if(row) {
        const diff=row.getBoundingClientRect().top-list.getBoundingClientRect().top;
        if(diff<0 || diff>list.clientHeight-45) list.scrollTop+=diff-list.clientHeight/2;
      }
    }
  } else {
    renderCode();
  }
  renderPanel();
  if(showPanel) jumpToPanel();
}

function events() {
  $('search-box').oninput=renderRail;
  $('search-box').onkeydown=e=>{
    if(e.isComposing) return;
    if(e.key==='Enter') $('contents').querySelector('.nav-entry')?.click();
    if(e.key==='Escape'&&e.target.value) {
      e.stopPropagation();e.preventDefault();e.target.value='';renderRail();
    }
  };
  $('panel').addEventListener('input',event=>{
    if(event.target.matches('input')) calculate();
  });
  $('panel').addEventListener('change',e=>{
    if(e.target.id==='choose-rule' && e.target.value) redirectRule(byName[e.target.value]);
  });
  document.addEventListener('click',e=>{
    const target=e.target.closest('button,a');
    if(!target) return;
    if(target.matches('a[href^="#"]')) {
      if(e.ctrlKey||e.metaKey||e.shiftKey||e.altKey) return;
      e.preventDefault();
      if(target.closest('#contents')||target.classList.contains('brand')){
        $('search-box').value='';mode='book';
      }
      navigate(target.getAttribute('href'));
      return;
    }
    const d=target.dataset;
    if(d.mode) {
      mode=d.mode; $('search-box').value='';renderRail();$('contents').scrollTop=0;
    } else if(d.ch) {
      openChapter=Number(d.ch)===openChapter ? 0 : Number(d.ch);
      renderRail();
      const row=$('contents').querySelector('[data-ch="'+d.ch+'"]');
      row.focus({preventScroll:true});
      if(openChapter) {
        const list=$('contents'),r=row.getBoundingClientRect(),bottom=row.nextElementSibling.getBoundingClientRect().bottom;
        const overflow=bottom-list.getBoundingClientRect().bottom;
        if(overflow>0) list.scrollTop+=Math.min(r.top-list.getBoundingClientRect().top,overflow+8);
      }
    } else if(d.rule) {
      if(target.closest('#contents')) $('search-box').value='';
      redirectRule(byName[d.rule]);
      if(target.closest('.vote-modes')) $('panel').querySelector('[data-rule="'+d.rule+'"]')?.focus({preventScroll:true});
    } else if(d.source) {
      sourceMode=d.source;codeOpen=true;renderCode();
      $('code-tabs').querySelector('[aria-pressed="true"]').focus({preventScroll:true});
    } else if(d.change) {
      const el=target.parentElement.querySelector('input');
      el.value=Math.max(0,Math.min(Number(el.max),Math.trunc(Number(el.value))+Number(d.change)));
      calculate();
    } else switch(target.id) {
      case 'menu-open': toggleMenu(true);break;
      case 'shade': case 'menu-close': toggleMenu(false);$('menu-open').focus();break;
      case 'about-open': $('about').showModal();break;
      case 'about-close': $('about').close();break;
      case 'toggle-code': codeOpen=!codeOpen;showCode();break;
      case 'copy-code': copyCode();break;
      case 'reset-fields': memory.delete(memoryKey(scenario));renderPanel();$('reset-fields').focus({preventScroll:true});break;
      case 'jump': jumpToPanel();break;
    }
  });
  window.addEventListener('hashchange',()=>{toggleMenu(false);render();});
  window.addEventListener('keydown',e=>{
    if(e.isComposing||e.ctrlKey||e.metaKey||e.altKey||$('about').open) return;
    if(e.key==='Escape') {
      const open=document.body.classList.contains('menu-open');
      toggleMenu(false);
      if(open) $('menu-open').focus(); else e.target.blur();
      return;
    }
    if(e.target.closest('input,select,textarea')) return;
    if(e.key==='/'){
      e.preventDefault();
      if(matchMedia('(max-width: 1050px)').matches) toggleMenu(true);
      $('search-box').focus();$('search-box').select();return;
    }
    if(document.body.classList.contains('menu-open') || e.target.closest('pre')) return;
    const idx = current.id + (e.key==='ArrowRight'?1:e.key==='ArrowLeft'?-1:0);
    if(idx!==current.id && entries[idx]) { e.preventDefault();navigate('#'+idx); }
  });
  matchMedia('(max-width: 1050px)').addEventListener('change',()=>toggleMenu(false));
}
try {
  boot();
  events();
  toggleMenu(false);
  render();
} catch(error) {
  console.error(error);
  mount($('article'), '<h1>无法载入研读本</h1><p>请用支持 WebAssembly 的浏览器打开完整文件，或在项目下运行 cargo run -- rust 27。</p>');
}
