// 以簡體作內部索引。只轉換展示的文字，保留資料鍵、Rust 字面值和使用者輸入。
const chinese = /*DICTIONARY*/;
const pairs=chinese.characters.join(' ').split(/\s+/).filter(Boolean);
const toHK=Object.fromEntries(pairs.map(pair=>[pair[0],pair[1]]));
const toSC=Object.fromEntries(pairs.map(pair=>[pair[1],pair[0]]));
const rules=Object.keys(chinese.phrases).sort((a,b)=>b.length-a.length);
const hkWords=new RegExp(rules.join('|')+'|[\\u3400-\\u9fff]','gu');
function hongKong(text){
  return text.replace(hkWords,key=>chinese.phrases[key]??toHK[key]??key);
}
function searchText(value){
  return value.replace(/[\u3400-\u9fff〇]/gu,key=>chinese.aliases[key]??toSC[key]??key)
    .replaceAll('选委会','选举委员会');
}
const preference='hk-basic-law-language';
const originalText=new WeakMap(), originalAttrs=new WeakMap();
let language='tc', pageTitleSC='', carryLanguage=location.protocol==='file:';
const localText=value=>language==='tc'?hongKong(value):value;
const localPage=/^(?:reader|index)\.html(?=#|$)/;
const govt='https://www.basiclaw.gov.hk/';
function localURL(href) {
  if(href.startsWith(govt)&&language==='tc')return href.replace('/sc/','/tc/');
  if(carryLanguage && localPage.test(href))return href.replace('.html','.html?lang='+language);
  return href;
}
function languageLink(url,caption,lang){
  return '<a href="'+escapeHTML(url)+'" translate="no" lang="'+lang+'" hreflang="'+lang+'" target="_blank" rel="noopener noreferrer">'+caption+icon('external')+'</a>';
}
function pageName(value){
  pageTitleSC=value;
  document.title=localText(value);
}
function paintText(node){
  if(!node)return;
  const initial=originalText.get(node)??node.data;
  if(!/[\u3400-\u9fff]/u.test(initial))return;
  const output=localText(initial);
  if(node.data!==output){
    originalText.set(node,initial);
    node.data=output;
  }
}
function writeLabel(el,text){
  el.textContent=text;
  paintText(el.firstChild);
}
function writeAttr(el,name,value){
  if(!originalAttrs.has(el))originalAttrs.set(el,new Map());
  originalAttrs.get(el).set(name,value);
  const output=name==='href'?localURL(value):localText(value);
  if(el.getAttribute(name)!==output)el.setAttribute(name,output);
}
// 靜態內容與新渲染的片段共用同一個入口。切換時原位更新，數值、焦點及回溯路徑不變。
function paintTree(el) {
  if(el.matches('script,style,[translate=no]'))return;
  for(const key of ['aria-label','title','placeholder','label','alt','href']){
    const raw=originalAttrs.get(el)?.get(key)??el.getAttribute(key);
    if(!raw)continue;
    if(key==='href'?!raw.startsWith(govt)&&!localPage.test(raw):!/[\u3400-\u9fff]/u.test(raw))continue;
    writeAttr(el,key,raw);
  }
  if(el.matches('pre,code,textarea,kbd'))return;
  for(let node=el.firstChild;node;node=node.nextSibling){
    if(node.nodeType===Node.TEXT_NODE)paintText(node);
    else if(node.nodeType===Node.ELEMENT_NODE)paintTree(node);
  }
}
function mount(el,markup){
  el.innerHTML=markup;
  paintTree(el);
}
function replaceView(old,markup){
  const template=document.createElement('template');
  template.innerHTML=markup;
  const next=template.content.firstElementChild;
  paintTree(next);
  old.replaceWith(next);
}
function useLanguage(code,save=false){
  language=code==='sc'?'sc':'tc';
  const root=document.documentElement;
  root.lang=language==='tc'?'zh-Hant-HK':'zh-Hans';
  if(save){
    try{localStorage.setItem(preference,language);}catch{carryLanguage=true;}
    const url=new URL(location.href);
    if(url.searchParams.has('lang')){
      url.searchParams.set('lang',language);
      try{history.replaceState(history.state,'',url.href);}catch{}
    }
  }
  for(const button of document.querySelectorAll('[data-lang]'))
    button.setAttribute('aria-pressed',String(button.dataset.lang===language));
  paintTree(document.body);
  if(pageTitleSC)document.title=localText(pageTitleSC);
  for(const meta of document.querySelectorAll('meta[name="description"],meta[property^="og:"]')){
    const sc=meta.dataset.sc;
    if(sc)meta.content=localText(sc);
  }
}
function startLanguage(){
  const pref=new URL(location.href).searchParams.get('lang');
  if(pref==='tc'||pref==='sc')carryLanguage=true;
  let saved=null;
  try{saved=localStorage.getItem(preference);}catch{carryLanguage=true;}
  useLanguage(pref==='tc'||pref==='sc'?pref:saved);
  for(const btn of document.querySelectorAll('[data-lang]')){
    btn.addEventListener('click',e=>{
      e.stopPropagation();
      useLanguage(btn.dataset.lang,true);
    });
  }
  window.addEventListener('storage',e=>{
    if(e.key===preference)useLanguage(e.newValue);
  });
}
