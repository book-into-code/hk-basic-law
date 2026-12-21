'use strict';
const $ = id => document.getElementById(id);
const icon = (name,extra='') => `<svg class="ic ${extra}" aria-hidden="true"><use href="#${name}"/></svg>`;
const escapeHTML = v => String(v).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'",'&#39;');
const bytes = encoded => Uint8Array.from(atob(encoded), c=>c.charCodeAt(0));
const decoder = new TextDecoder('utf-8',{fatal:true});
const functions = { /*FUNCTIONS*/ };
const sourceRefs = { /*LOCATIONS*/ };
const han = ['','一','二','三','四','五','六','七','八','九'];
const groups = [
  ['立法与表决', ['government','member','repass','censure','impeach','draft','dissolve','dispute']],
  ['公职与任期', ['chief','president','official','term','acting','tribunal']],
  ['选举与提名', ['nominate','ballot','committee','functional','district','quota']],
  ['总则、中央与特区', ['legacy','return','office']],
  ['权利、专业与证件', ['privacy','profession','passport']],
  ['经济', ['reserve','lease','rent']],
  ['解释、修改与附则', ['refer','amend','continuity']]
];
let rust, data, entries, byName, current, scenario;
let activeCode='', toastTimer;
const memory = new Map();
function read(pointer) {
  const start = Number(pointer & 0xffffffffn), len = Number(pointer >> 32n);
  return JSON.parse(decoder.decode(new Uint8Array(rust.memory.buffer,start,len)));
}
const selected = (a,b) => a===b ? ' aria-current="page"' : '';
const outside = (url,text) => `<a href="${escapeHTML(url)}" target="_blank" rel="noopener noreferrer">${text}${icon('external')}</a>`;
function paired(s) { return ['government','member'].includes(s?.id); }
function allFor(p) { return data.scenarios.filter(s=>s.sources.includes(p.id)); }
function preferred(p) {
  const options = allFor(p);
  return options.find(s=>s.sources[0]===p.id) || options[0];
}
// 同一套 Rust 着色用于文档、函数对照和研读本。只给已收录的类型加链接。
const rustKeywords = new Set('as break const continue crate else enum false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type use where while macro_rules'.split(' '));
function highlighted(text, linkType) {
  const tokens=/(\/\/.*|"(?:[^"\\]|\\.)*"|'[a-z_]+|\b\d[\d_]*\b|\$[a-z_]+|[A-Za-z_\u3400-\u9fff][A-Za-z0-9_\u3400-\u9fff]*!?|=>|->)/gu;
  let end=0, out='';
  for(const match of text.matchAll(tokens)){
    const word=match[0], value=escapeHTML(word);
    out+=escapeHTML(text.slice(end,match.index));
    end=match.index+word.length;
    const kind=word.startsWith('//')?'comment':word.startsWith('"')?'str':
      word.endsWith('!')?'macro':/^\d/.test(word)?'num':
      word.startsWith("'")||word.startsWith('$')?'life':
      rustKeywords.has(word)||word==='=>'||word==='->'?'kw':
      /^(?:[A-Z]|u(?:8|16|32|64|size)$|bool$|str$)/.test(word)?'type':
      text[end]==='('?'call':'';
    const link=linkType?.(word);
    out+=link?`<a class="hl-${kind}" href="${escapeHTML(link)}">${value}</a>`:
      kind?`<span class="hl-${kind}">${value}</span>`:value;
  }
  return out+escapeHTML(text.slice(end));
}
function stepper(i, field, value, label=field.label) {
  return `<span class="stepper"><button data-change="-1" aria-label="减少${label}">−</button><input id="field${i}" type="number" inputmode="numeric" min="0" max="${field.max}" step="1" aria-label="${label}" value="${escapeHTML(value)}"><button data-change="1" aria-label="增加${label}">+</button></span>`;
}

const memoryKey = s => paired(s)?'ordinary':s.id;

function inputControls(s) {
  const values=memory.get(memoryKey(s))||s.fields.map(f=>f.initial);
  const inputs = s.fields.map((f,i) => f.boolean?
      `<label class="field"><span>${f.label}</span><input type="checkbox" role="switch" class="switch" id="field${i}" ${Number(values[i])?'checked':''} aria-label="${f.label}"></label>`:
      `<div class="field"><label for="field${i}">${f.label}</label>${stepper(i,f,values[i])}</div>`);
  const voteInput = i=>stepper(i,s.fields[i],values[i]);
  const votes=paired(s)?`
    <div class="vote-modes"><button data-rule="government" aria-pressed="${s.id==='government'}">政府法案</button>
       <button data-rule="member" aria-pressed="${s.id==='member'}">议员个人提案</button></div>
    <div id="seats" role="img"></div>
    <div class="vote-table">
      <span></span><span>出席</span><span>赞成</span>
      <label for="field0">选举委员会组</label>${voteInput(0)}${voteInput(1)}
      <label for="field2">功能团体及<span>分区直选组</span></label>${voteInput(2)}${voteInput(3)}
    </div>`:'';
  return votes || inputs.join('');
}

function seatLayout() {
  const marks = [];
  [12,15,18,21,24].forEach((n,row)=>{
    const r=55+row*14.8;
    for(let i=0;i<n;i++) {
      const angle=(i+.5)*Math.PI/n;
      marks.push({r,angle});
    }
  });
  marks.sort((l,r)=>l.angle-r.angle || r.r-l.r);
  return marks;
}
function drawSeats(values) {
  const slot=$('seats');
  if(!slot) return;
  if(!values) {
    mount(slot, '<p class="invalid-chart">检查出席人数和赞成票后重新绘制。</p>');
    writeAttr(slot, 'aria-label', '票数输入有误');
    return;
  }
  const [a,y,b,z]=values, yes=y+z, present=a+b, groups=[scenario.fields[0].max,scenario.fields[2].max];
  const total=groups[0]+groups[1];
  const counts = [yes,present-yes,total-present];
  const labels=['赞成','其余出席','缺席'];
  const marks=seatLayout();
  // 只绘制席位与输入的关系。表决结果和法定门槛均来自 Rust。
  if(marks.length!==total) throw new Error('席位布局与附件二不一致');
  const dots=marks.map(({r,angle},i)=>{
    const first=i<groups[0], j=first?i:i-groups[0];
    const state = j < (first?y:z)?0:j<(first?a:b)?1:2;
    const x=126-r*Math.cos(angle)+(first?-3:3),cy=123-r*Math.sin(angle);
    return `<circle cx="${x.toFixed(1)}" cy="${cy.toFixed(1)}" r="5.08" class="seat s${state}"/>`;
  }).join('');
  const info = labels.map((name,i)=>name+counts[i]).join('，');
  writeAttr(slot, 'aria-label', info);
  mount(slot, `<svg class="assembly" viewBox="0 0 252 126" aria-hidden="true">${dots}
     <text x="126" y="104" text-anchor="middle" class="vote-total">${yes}</text>
     <text x="126" y="121" text-anchor="middle" class="vote-sub">赞成票</text></svg>
     <div class="key">${labels.map((title,i)=>`<span><i class="s${i}"></i>${title} <b>${counts[i]}</b></span>`).join('')}</div>`);
}
function calculate() {
  const fields=scenario.fields.map((f,i)=>$('field'+i));
  const raw=fields.map((el,i)=>scenario.fields[i].boolean ? Number(el.checked) : el.value);
  memory.set(memoryKey(scenario),raw);
  let error='';
  const values=raw.map(Number);
  fields.forEach((el,i)=>{
    const f=scenario.fields[i], n=values[i];
    const invalid=raw[i]===''||!Number.isSafeInteger(n)||n<0||n>f.max;
    el.setAttribute('aria-invalid',String(invalid));
    if(invalid && !error) error=`请为「${f.label}」输入 0 到 ${f.max} 之间的整数。`;
    if(!f.boolean) {
      el.previousElementSibling.disabled=raw[i]!==''&&n<=0;
      el.nextElementSibling.disabled=n>=f.max;
    }
  });
  const r=error?{error}:read(rust.evaluate(scenario.idx, values.length, ...values));
  drawSeats(r.error?null:values);
  const result=$('result');
  result.dispatchEvent(new CustomEvent('computed', {detail:{values, report:r}}));
  result.className=r.error?'invalid':r.passed?'pass':'miss';
  if(r.error) {
    mount(result, `<div class="outcome">${icon('info')}请检查输入</div><p>${escapeHTML(r.error)}</p>`);
    return;
  }
  mount(result, `<div class="outcome">${icon(r.passed?'check':'info')}${escapeHTML(r.summary)}</div>
    ${r.checks.map(([name,met,text])=>`<div class="breakdown ${met?'':'unmet'}"><span>${icon(met?'check':'close')}${escapeHTML(name)}</span><b>${escapeHTML(text)}</b></div>`).join('')}`);
}
function announce(message) {
  clearTimeout(toastTimer);
  writeLabel($('toast'), message);
  $('toast').hidden=false;
  toastTimer=setTimeout(()=>$('toast').hidden=true, 2600);
}
async function copyCode(text=activeCode) {
  try {
    await navigator.clipboard.writeText(text);
    announce("已复制 Rust 代码");
  } catch {
    // 只复制源文本，跳过逐行注释和旁边的查询计数。
    const area=document.createElement('textarea');
    area.readOnly=true;
    area.value=text;
    area.style.cssText='position:fixed;top:0;left:-9999px';
    const focused=document.activeElement;
    document.body.append(area);
    area.select();
    let copied=false;
    try{copied=document.execCommand('copy');}catch{}
    area.remove();
    focused?.focus({preventScroll:true});
    if(copied)announce("已复制 Rust 代码");
    else window.prompt(localText('请复制以下 Rust 代码'),text);
  }
}

/*LANGUAGE*/
function boot() {
  startLanguage();
  const module = new WebAssembly.Module(bytes('/*WASM*/'));
  rust=new WebAssembly.Instance(module).exports;
  data=read(rust.catalogue());
  entries=data.entries;
  byName=Object.fromEntries(data.scenarios.map(s=>[s.id,s]));
}
