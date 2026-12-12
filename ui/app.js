'use strict';
const $ = id => document.getElementById(id);
const all = q => [...document.querySelectorAll(q)];
const native = window.chrome?.webview;
const send = (op, data = {}) => native?.postMessage({op, ...data});
const icons = {
  bookmark:'M6 4q0-1 1-1h10q1 0 1 1v17l-6-4-6 4Z',
  history:'M3.3 8a9 9 0 1 1 .2 8M3 3v6h6M12 7v5l3 2',
  download:'M12 3v12m-5-5 5 5 5-5M4 16v3q0 2 2 2h12q2 0 2-2v-3',
  restore:'M3 5v6h6M4 10Q7 4 14 5T21 13Q20 21 9 20',
  globe:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3Q4 12 12 21Q20 12 12 3Z',
  keyboard:'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
  up:'M6 15l6-6 6 6',down:'M6 9l6 6 6-6', mute:'M4 10h4l5-4v12l-5-4H4ZM17 10l4 4m-4 0 4-4',
  more:'M5 12h.1M12 12h.1M19 12h.1', 
  plus: 'M12 5v14M5 12h14', x:'M6 6l12 12M6 18 18 6',
  back:'M20 12H4m7-7-7 7 7 7', forward:'M4 12h16m-7-7 7 7-7 7',
  arrow:'M4 12h16m-7-7 7 7-7 7', reload:'M20 4v6h-6 M20 10a8.2 8.2 0 1 0-.8 6',
  image:'M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM3 17l6-6 5 5 2-2 5 4M16 8a1 1 0 1 1-2 0 1 1 0 0 1 2 0',
  home:'M3 11 12 3l9 8v8q0 2-2 2h-5v-7h-4v7H5q-2 0-2-2Z',
  search:'M17 10.5a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0ZM15.5 15.5 21 21',
  star:'m12 2.7 3 6.1 6.6 1-4.8 4.7 1.1 6.6-5.9-3.2-5.9 3.2 1.1-6.6-4.8-4.7 6.6-1Z',
  puzzle:'M8 4V3a2.5 2.5 0 1 1 5 0v1h5q2 0 2 2v4h1a2.5 2.5 0 0 1 0 5h-1v4q0 2-2 2h-4v-1a2.5 2.5 0 0 0-5 0v1H5q-2 0-2-2v-4h1a2.5 2.5 0 0 0 0-5H3V6q0-2 2-2Z',
  sliders:'M3 6h4m4 0h10M3 12h10m4 0h4M3 18h4m4 0h10M11 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M17 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0M11 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
  shield:'M12 2 3 5.6v5.1c0 5.6 4.6 9.4 9 11.3 4.4-1.9 9-5.7 9-11.3V5.6ZM8 12l3 3 5-6',
  lock:'M7 10V7a5 5 0 1 1 10 0v3M6 10h12a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2ZM12 14v3',
  brush:'M9 14 18 3a2.2 2.2 0 0 1 3 3l-11 9M3 21c4 0 8 .1 8-4a3.5 3.5 0 0 0-7 0c0 2-1 3-2 4z',
  upload:'M12 16V3M7 8l5-5 5 5M4 15v4q0 2 2 2h12q2 0 2-2v-4',
  edit:'M4 16 16 4a2.8 2.8 0 0 1 4 4L8 20l-5 1zM14 6l4 4',
  trash:'M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7'
};
function icon(el, name) {
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  for (const [key,val] of Object.entries({viewBox:'0 0 24 24',fill:'none',stroke:'currentColor','stroke-linecap':'round','stroke-linejoin':'round','stroke-width':'1.8','aria-hidden':'true'}))svg.setAttribute(key,val);
  const path=document.createElementNS(svg.namespaceURI,'path'); path.setAttribute('d',icons[name]);svg.append(path);el.replaceChildren(svg);
  if(el.title)el.setAttribute('aria-label',el.title);
  return el;
}
all('[data-i]').forEach(el=>icon(el,el.dataset.i));
const node=(tag,cls='',text='')=>{const el=document.createElement(tag);el.className=cls;el.textContent=text;return el};
function btn(title, action, glyph='', cls=''){
  const el=node('button',cls,glyph?'':title);el.title=title;el.type='button';
  el.setAttribute('aria-label',title);if(glyph)icon(el,glyph);el.onclick=action;return el;
}
let noticeTimer;
function notify(message) {
  const t=$('toast');clearTimeout(noticeTimer);(all('dialog[open]').at(-1)||document.body).append(t);
  t.hidden=false;t.textContent=message;noticeTimer=setTimeout(()=>t.hidden=true,4600);
}

const themes = [
  ['Сланец','#24272e','#b9cff5','#f1f3f6'],
  ['Север','#152630','#87f0d2','#ecf8fb'],['Лаванда','#241d37','#cdb0ff','#f1eaff'],
  ['Гранат','#361e26','#ffacb5','#fff0ef'],['Хвоя','#102f2a','#b7f28c','#f1faed'],
  ['Океан','#142341','#92c8ff','#edf4ff'],['Графит','#202226','#f8c571','#f4f4f5'],
  ['Бумага','#f5f7fa','#217266','#15232d'],['Песок','#fbf4e9','#9e452e','#34231f']
];
const scenes={alpine:'Сумерки',fjord:'Полярная ночь',amber:'Закат',mist:'Туманный залив',iris:'Сиреневый вечер'};
const defaults={base:themes[0][1],accent:themes[0][2],ink:themes[0][3],scene:'alpine',engine:'ddg',dim:10,clock:true,icons:true,glass:true,fit:'cover',
  startup:'home',sleepSeconds:'120',density:'regular',focal:'center',corners:'round',captions:true,showPins:true,openNew:false,bookBar:false,homeButton:true,defaultZoom:100,scripts:true,
  saveHistory:true,retention:'30',saveDownloads:true,tracking:'balanced',noPopups:false,quiet:false,media:false,location:false};
const starters=[
  {name:'YouTube',url:'https://www.youtube.com/',symbol:'youtube'},
  {name:'Википедия',url:'https://ru.wikipedia.org/',symbol:'wikipedia'},
  {name:'GitHub',url:'https://github.com/',symbol:'github'},
  {name:'Telegram',url:'https://web.telegram.org/',symbol:'telegram'},
  {name:'Карты',url:'https://www.openstreetmap.org/',symbol:'maps'}
];
let prefs={...defaults},pins=structuredClone(starters),wallURL='';
try{Object.assign(prefs,JSON.parse(localStorage.getItem('appearance')||'{}'));}catch{}
function persist(){
  try {localStorage.setItem('appearance',JSON.stringify(prefs));}catch{notify('Не удалось сохранить оформление. Проверьте место на диске.');}
}
const db=new Promise((resolve,reject)=>{
  const req=indexedDB.open('LaxHome',2);
  req.onupgradeneeded=()=>{
    if(!req.result.objectStoreNames.contains('home'))req.result.createObjectStore('home');
    for(const store of ['visits','files'])if(!req.result.objectStoreNames.contains(store)){
      req.result.createObjectStore(store,{keyPath:'key'}).createIndex('time','time');
    }
  };req.onblocked=()=>notify('Закройте окна старой версии LaxSearch для обновления данных.');
  req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error);
});
async function storage(key,value){
  const con=await db,write=value!==undefined;
  return new Promise((resolve,reject)=>{
    const tx=con.transaction('home',write?'readwrite':'readonly'),s=tx.objectStore('home');
    const req=write?(value===null?s.delete(key):s.put(value,key)):s.get(key);
    tx.oncomplete=()=>resolve(req.result);tx.onabort=()=>reject(tx.error);
  });
}
function luminance(hex){
  const c=hex.slice(1).match(/../g).map(part=>Number.parseInt(part,16)/255).map(x=>x<.04045?x/12.92:((x+.055)/1.055)**2.4);
  return .2126*c[0]+.7152*c[1]+.0722*c[2];
}
function theme(){
  const style=document.documentElement.style;
  for(const key of ['base','accent','ink']){
    if(!/^#[0-9a-f]{6}$/i.test(prefs[key]))prefs[key]=defaults[key];
    style.setProperty('--'+key,prefs[key]); $(key).value=prefs[key];
  }
  const dark=luminance(prefs.base)<.4;
  style.colorScheme=dark?'dark':'light';
  style.setProperty('--strip',dark?'color-mix(in srgb,var(--base) 74%,#040814)':'color-mix(in srgb,var(--base) 92%,#394e69)');
  style.setProperty('--on-accent',luminance(prefs.accent)>.2?'#102029':'#ffffff');
  const color=parseInt(prefs.base.slice(1),16);
  send('frame',{color:(color>>16)|((color&255)<<16)|(color&0xff00),dark});
  all('#themes button').forEach((e,i)=>e.classList.toggle('selected',themes[i][1]===prefs.base&&themes[i][2]===prefs.accent&&themes[i][3]===prefs.ink));
}
function wallpaper(){
  const key=prefs.scene==='photo'&&wallURL?'photo':(Object.hasOwn(scenes,prefs.scene)?prefs.scene:'fjord');
  const url=key==='photo'?wallURL:key==='alpine'?'alpine.webp':key+'.svg';
  document.documentElement.style.setProperty('--wall','url("'+url+'")');
  document.documentElement.style.setProperty('--dim',String(prefs.dim/100));
  $('scene').textContent=scenes[key]||'Свой фон';
  $('dim').value=prefs.dim;$('dimVal').value=prefs.dim+'%';
  $('wordmark').hidden=prefs.clock;
  $('wall').style.backgroundSize=prefs.fit==='stretch'?'100% 100%':prefs.fit;
  $('wall').style.backgroundPosition=prefs.focal;
  document.body.dataset.density=prefs.density;document.body.dataset.corners=prefs.corners;
  document.body.dataset.captions=String(prefs.captions);$('pins').hidden=!prefs.showPins;
  $('fit').value=prefs.fit;$('glass').checked=prefs.glass;$('deleteWall').hidden=!wallURL;
  document.body.dataset.glass=String(prefs.glass);
  $('time').hidden=!prefs.clock;$('clockToggle').checked=prefs.clock;$('iconToggle').checked=prefs.icons;
  $('scenes').replaceChildren();
  for(const [id,name] of Object.entries({...scenes,...(wallURL?{photo:'Свой фон'}:{})})){
    const e=btn(name,()=>chooseScene(id));e.textContent='';e.style.backgroundImage='url("'+(id==='photo'?wallURL:id+'-sm.webp')+'")';
    e.classList.toggle('selected',key===id);$('scenes').append(e);
  }
}
function chooseScene(name){prefs.scene=name;wallpaper();persist();}
function setWallBlob(blob){
  if(wallURL)URL.revokeObjectURL(wallURL);
  wallURL=blob?URL.createObjectURL(blob):'';
}
for(const [name,base,accent,ink] of themes){
  const e=btn(name,()=>{Object.assign(prefs,{base,accent,ink});theme();persist()});e.textContent='';
  e.style.background='linear-gradient(135deg,'+base+' 54%,'+accent+' 55%)';$('themes').append(e);
}
for(const key of ['base','accent','ink'])$(key).oninput=e=>{
  prefs[key]=e.target.value;
  if(key==='base')prefs.ink=luminance(prefs.base)>.22?'#10202a':'#f5f8fb';
  if(key==='ink'&&Math.abs(luminance(prefs.ink)-luminance(prefs.base))<.10){
    prefs.ink=luminance(prefs.base)>.22?'#10202a':'#f5f8fb';
  }
  theme();persist();
};
$('dim').oninput=e=>{prefs.dim=Number(e.target.value);wallpaper();persist();};
$('clockToggle').onchange=e=>{prefs.clock=e.target.checked;wallpaper();persist();};
$('iconToggle').onchange=e=>{prefs.icons=e.target.checked;renderPins();renderTabs();persist();};
$('cycle').onclick=()=>{const keys=[...Object.keys(scenes),...(wallURL?['photo']:[])];chooseScene(keys[(keys.indexOf(prefs.scene)+1)%keys.length]);};
$('reset').onclick=async()=>{
  for(const key of ['base','ink','accent','clock','dim','scene','glass','fit','density','focal','corners','captions','showPins'])prefs[key]=defaults[key];
  theme();wallpaper();paintPrefs();persist();
};
async function imageFile(input,limit,allowICO=false){
  const f=input.files[0];input.value='';if(!f)return null;
  if(f.size>limit)throw new Error('Слишком большой файл. Лимит: '+(allowICO?'1 МБ':'25 МБ')+'.');
  const allowed=['image/png','image/jpeg','image/webp','image/gif'];
  if(allowICO)allowed.push('image/x-icon','image/vnd.microsoft.icon');
  if(!allowed.includes(f.type))throw new Error('Выберите PNG, JPEG, WebP или GIF.');
  const image=new Image();image.src=URL.createObjectURL(f);
  try{await image.decode();if(image.naturalWidth*image.naturalHeight>40000000)throw Error();}
  catch{throw new Error('Проверьте формат и размер изображения.');}
  finally{URL.revokeObjectURL(image.src);}
  return f;
}
$('wallFile').onchange=async e=>{
  try{const file=await imageFile(e.target,25*1024*1024);if(!file)return;
    await storage('wall',file);setWallBlob(file);chooseScene('photo');
  }catch(e){notify(e.message||'Не удалось сохранить фон.');}
};
all('.upload').forEach(label=>label.onkeydown=e=>{if(['Enter',' '].includes(e.key)){e.preventDefault();label.querySelector('input').click();}});
function tick(){
  const d=new Date();$('clock').textContent=d.toLocaleTimeString('ru-RU',{hour:'2-digit',minute:'2-digit'});
  $('date').textContent=d.toLocaleDateString('ru-RU',{weekday:'long',day:'numeric',month:'long'});
}
tick();setInterval(()=>{if(!document.hidden&&prefs.clock&&!current()?.url)tick();},10000);

const engines={ddg:'https://duckduckgo.com/?q=',google:'https://www.google.com/search?q=',yandex:'https://ya.ru/search/?text=',bing:'https://www.bing.com/search?q=',brave:'https://search.brave.com/search?q='};
function destination(value, forceAddress=false){
  let raw=value.trim();if(!raw)return null;
  if(/^https?:\/\//i.test(raw))raw=raw.replace(/^http:/i,'https:');
  else if(/^[a-z][a-z\d+.-]*:/i.test(raw)&&!/^[\w.-]+:\d+(?:[/?#]|$)/.test(raw))return null;
  else if(forceAddress || (!/\s/.test(raw)&&/^(localhost(?=[:/?#]|$)|\[[\da-f:]+\]|[^/:?#]+\.[^/:?#]+)/i.test(raw))) raw='https://'+raw;
  else return (engines[prefs.engine]||engines.ddg)+encodeURIComponent(raw);
  try {
    const u=new URL(raw);
    if(u.protocol!=='https:'||!u.hostname||u.username||u.password||u.hostname==='ui.laxsearch.invalid'||u.href.length>32768)return null;
    return u.href;
  }catch{return null;}
}
function validHTTPS(v){
  if(typeof v!=='string'||!v.startsWith('https://'))return false;
  return destination(v,true)!==null;
}
const hostname=url=>{try{return new URL(url).hostname;}catch{return '';}};
function loadIcon(box,info,showRemote=true){
  const fallback=()=>box.replaceChildren(node('div','symbol',(info.name||hostname(info.url)||'?').slice(0,1).toUpperCase()));
  if(info.symbol && !info.icon){
    const local={youtube:'▶',wikipedia:'W',github:'GH',telegram:'➤',maps:'◎'};
    if(Object.hasOwn(local,info.symbol)){box.replaceChildren(node('div','symbol '+info.symbol,local[info.symbol]));return;}
  }
  let src='';
  if(info.icon?.startsWith('data:image/'))src=info.icon;
  else if(showRemote&&prefs.icons&&validHTTPS(info.url)){
    const u=new URL(info.url);src=u.origin+'/favicon.ico';
    if(validHTTPS(info.favicon)&&new URL(info.favicon).origin===u.origin)src=info.favicon;
  }
  if(!src)return fallback();
  const img=new Image();img.alt='';img.referrerPolicy='no-referrer';img.onerror=()=>{if(img.parentNode===box)fallback();};img.src=src;box.replaceChildren(img);
}
let serial=0,active=0,tabs=[];
const current=()=>tabs.find(t=>t.id===active);
function newTab(url='',index=tabs.length){
  const t={id:++serial,title:'Главная',url:'',back:false,forward:false,loading:false};
  tabs.splice(index,0,t);selectTab(t.id);if(url)openSite(url);else if(!document.querySelector('dialog[open]'))$('query').focus();
}
function closeTab(id){
  const index=tabs.findIndex(t=>t.id===id);if(index<0)return;
  if(tabs[index].url&&prefs.saveHistory) {
    closed.unshift({url:tabs[index].url,index});closed.splice(25);$('recent').disabled=false;
  }
  if(findTab===id)hideFind();
  tabs.splice(index,1);send('close',{id});
  if(!tabs.length){newTab();return;}
  if(active===id)selectTab(tabs[Math.min(index,tabs.length-1)].id);
  else renderTabs();
  saveSession();
}
function selectTab(id){
  const t=tabs.find(t=>t.id===id);if(!t)return;
  if(findTab&&findTab!==id)hideFind();
  if(active!==id&&current())current().hiddenSince=Date.now();
  active=id;t.sleeping=false;t.hiddenSince=0;
  if(t.deferred){t.deferred=false;t.loading=true;send('open',{id:t.id,url:t.url});}
  $('address').blur();$('query').value='';render();
  saveSession();if(!document.querySelector('dialog[open]'))send('select',{id:t.url?t.id:0,focus:true});
}
function home(){
  const t=current();hideFind();send('close',{id:active});
  t.id=++serial;active=t.id;Object.assign(t,{url:'',title:'Главная',favicon:'',loading:false,back:false,forward:false,committed:'',muted:false,zoom:prefs.defaultZoom});selectTab(active);
}
function openSite(url){
  if(!validHTTPS(url)){notify('Проверьте адрес. Поддерживаются только сайты HTTPS.');return;}
  if(!native){notify('Чтобы открыть сайт, запустите LaxSearch.exe.');return;}
  const t=current();hideFind();Object.assign(t,{url,loading:true,title:hostname(url),favicon:''});
  $('address').blur();$('query').blur();render();send('select',{id:active});send('open',{id:active,url});
}
function renderTabs(){
  if(drag?.moving)return;
  const strip=$('tabs');const previous=strip.scrollLeft;strip.replaceChildren();
  for(const t of tabs){
    const tab=node('div','tab');tab.dataset.id=t.id;tab.role='tab';tab.tabIndex=0;tab.ariaSelected=String(t.id===active);tab.title=t.title;
    const mark=node('i');if(!t.url)icon(mark,'home');else loadIcon(mark,{...t,name:hostname(t.url)},!!t.favicon);
    const close=btn('Закрыть вкладку',e=>{e.stopPropagation();closeTab(t.id)},'x');
    if(t.muted)icon(mark,'mute');
    tab.classList.toggle('asleep',!!t.sleeping||!!t.deferred);
    if(t.sleeping||t.deferred)tab.title+=' · В спящем режиме';
    tab.append(mark,node('span','',t.title),close);
    tab.addEventListener('pointerdown',e=>startDrag(e,t.id,tab));
    tab.oncontextmenu=e=>{e.preventDefault();tabMenu(t);};
    tab.onclick=()=>{if(!ignoreTabClick)selectTab(t.id);};tab.onauxclick=e=>{if(e.button===1)closeTab(t.id)};
    tab.onkeydown=e=>{if(e.target===tab&&e.key==='Enter')selectTab(t.id);};strip.append(tab);
  }
  strip.scrollLeft=previous;strip.querySelector('[aria-selected=true]')?.scrollIntoView({block:'nearest',inline:'nearest'});
}
function render(){
  const t=current();if(!t)return;
  document.body.dataset.web=String(!!t.url);if(!t.url&&prefs.clock)tick();
  if(document.activeElement!==$('address'))$('address').value=t.url;
  $('back').disabled=!t.back;$('forward').disabled=!t.forward;
  $('reload').title=t.loading?'Остановить':'Обновить (Ctrl+R)';icon($('reload'),t.loading?'x':'reload');
  $('progress').hidden=!t.loading;icon($('where'),t.url?'lock':'search');
  const z=t.zoom||Number(prefs.defaultZoom);$('zoomLevel').hidden=!t.url||z===100;$('zoomLevel').textContent=z+'%';
  $('pin').classList.toggle('saved',!!t.url&&pins.some(p=>p.url===t.url));renderTabs();
}
for(const name of ['search','omnibox'])$(name).onsubmit=e=>{
  e.preventDefault();const input=$(name==='search'?'query':'address');if(input.value.trim())openSite(destination(input.value));
};
$('address').onfocus=e=>e.target.select();
$('address').onblur=()=>{$('address').value=current()?.url||'';};
$('engine').value=prefs.engine;$('engine').onchange=e=>{prefs.engine=e.target.value;$('searchProvider').value=prefs.engine;persist();};
$('home').onclick=home;$('new').onclick=()=>newTab();
$('reload').onclick=()=>{const t=current();if(t.url)send(t.loading?'stop':'reload',{id:active});else $('query').focus();};
for(const key of ['back','forward'])$(key).onclick=()=>send(key,{id:active});
function shortcut(action){
  if(document.querySelector('dialog[open]'))return;
  switch(action){
    case 'reopen':reopen();break;
    case 'moveLeft':case 'moveRight':moveTab(active,tabs.indexOf(current())+(action==='moveLeft'?-1:1));break;
    case 'history':case 'downloads':case 'bookmarks':showPane(action);break;
    case 'find':showFind();break;
    case 'mute':mute(current());break;
    case 'zoomIn':case 'zoomOut':case 'zoomReset':changeZoom(action);break;
    case 'new':newTab();break;
    case 'close':closeTab(active);break;
    case 'address':send('focusBar');$('address').focus();$('address').select();break;
    case 'next':case 'prev':selectTab(tabs[(tabs.indexOf(current())+(action==='next'?1:-1)+tabs.length)%tabs.length].id);break;
    case 'reload':case 'home':case 'back':case 'forward':case 'pin':$(action).click();break;
  }
}
document.addEventListener('keydown',e=>{
  if(e.key==='Escape'&&e.target===$('address')){$('address').blur();return;}
  if(e.target===$('findInput')&&e.key==='Escape'){hideFind(true);return;}
  const command=e.ctrlKey?({KeyH:'history',KeyJ:'downloads',KeyB:e.shiftKey?'bookmarks':null,KeyM:'mute',KeyF:'find',
    Equal:'zoomIn',Minus:'zoomOut',Digit0:'zoomReset',PageUp:e.shiftKey?'moveLeft':'prev',PageDown:e.shiftKey?'moveRight':'next',KeyT:e.shiftKey?'reopen':'new',KeyW:'close',KeyL:'address',KeyD:'pin',KeyR:'reload',Tab:e.shiftKey?'prev':'next'})[e.code]:e.altKey?({Home:'home',ArrowLeft:'back',ArrowRight:'forward'})[e.code]:e.key==='F5'?'reload':null;
  if(command){e.preventDefault();shortcut(command);}
});
function showDialog(id){
  hideFind();send('select',{id:0,focus:true});
  $(id).showModal();$(id).scrollTop=0;$('toast').hidden=true;
}
all('dialog').forEach(d=>{
  d.addEventListener('close',()=>{document.body.append($('toast'));$('toast').hidden=true;
    if(!document.querySelector('dialog[open]'))send('select',{id:current()?.url?active:0,focus:true});});
  d.addEventListener('click',e=>{if(e.target===d){const r=d.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)d.close();}});
});
all('.dismiss').forEach(e=>e.onclick=()=>e.closest('dialog').close());
function showPane(key){
  all('#settings .panel').forEach(el=>el.hidden=el.id!==key);
  $('paneTitle').textContent=all('#sections button').find(el=>el.dataset.pane===key)?.textContent||'Настройки';
  all('#sections button').forEach(el=>el.classList.toggle('active',el.dataset.pane===key));
  if(!$('settings').open)showDialog('settings');
  if(key==='extensions')send('extensions');
  paneChanged(key);
  $('settings').scrollTop=0;
}
all('[data-pane]').forEach(el=>el.onclick=()=>showPane(el.dataset.pane));
$('net').onclick=()=>showPane('network');$('addons').onclick=()=>showPane('extensions');
$('options').onclick=()=>showPane('general');$('customize').onclick=()=>showPane('look');

let editing=-1,draft={},position=0;
function renderPins(){
  $('pins').replaceChildren();renderBookmarks();
  pins.forEach((p,idx)=>{
    if(p.onHome===false)return;
    const cell=node('div','pin');const open=btn(p.name,()=>navigateBookmark(p.url));
    const tile=node('div','tile');loadIcon(tile,p);open.replaceChildren(tile,node('span','caption',p.name));
    open.title=p.name+'\n'+p.url;open.oncontextmenu=e=>{e.preventDefault();editPin(idx)};
    open.onauxclick=e=>{if(e.button===1)newTab(p.url);};
    cell.append(open,btn('Изменить: '+p.name,()=>editPin(idx),'edit','edit'));$('pins').append(cell);
  });
  const cell=node('div','pin'),add=btn('Добавить сайт',()=>editPin(-1));
  add.id='addPin';add.replaceChildren(icon(node('div','tile plus'),'plus'),node('span','caption','Добавить'));
  cell.append(add);$('pins').append(cell);
}
function updatePreview(){
  const url=destination($('pinURL').value,true);
  const base=hostname(url)===hostname(draft.url)?draft:{icon:draft.icon};
  loadIcon($('iconPreview'),{...base,url,name:$('pinName').value},false);
  $('earlier').disabled=position<=0;$('later').disabled=position>=pins.length-1;$('order').querySelector('span').textContent='Позиция: '+(position+1);
}
function editPin(index,info={}){
  editing=index;const edit=index>=0;position=edit?editing:pins.length;
  draft={...(edit?pins[index]:info)};
  $('pinTitle').textContent=edit?'Изменить закладку':'Новая закладка';
  $('onHome').checked=draft.onHome!==false;$('folderName').value=draft.folder||'';
  $('savePin').textContent='Сохранить';
  $('pinName').value=(draft.name||'').slice(0,100);$('pinURL').value=draft.url||'';
  $('deletePin').hidden=$('order').hidden=!edit;updatePreview();showDialog('bookmark');$('pinName').focus();
}
$('pinName').oninput=$('pinURL').oninput=updatePreview;
$('earlier').onclick=()=>{position--;updatePreview();};$('later').onclick=()=>{position++;updatePreview();};
$('pin').onclick=()=>{
  const t=current();editPin(pins.findIndex(p=>p.url===t.url),t.url?{name:t.title,url:t.url,favicon:t.favicon}:{});
};
$('autoIcon').onclick=()=>{draft.icon='';draft.symbol='';updatePreview();if(!prefs.icons)notify('Включите загрузку иконок в настройках оформления.');};
$('iconFile').onchange=async e=>{
  try{
    const file=await imageFile(e.target,1024*1024,true);if(!file)return;
    const reader=new FileReader();reader.onload=()=>{draft.icon=reader.result;updatePreview();};reader.readAsDataURL(file);
  }catch(e){notify(e.message);}
};
async function commitPins(next){
  try{
    await storage('pins',next);pins=next;renderPins();render();$('bookmark').close();
  }catch{notify('Не удалось сохранить список. Проверьте свободное место на диске.');}
}
$('editPin').onsubmit=async e=>{
  e.preventDefault();const name=$('pinName').value.trim(),url=destination($('pinURL').value,true);
  if(!url||!name||url.length>2048){notify('Проверьте название и адрес сайта.');return;}
  const next=pins.slice();
  if(editing>=0)next.splice(editing,1);
  if(next.some(p=>p.url===url)){notify('Этот адрес уже закреплён.');return;}
  const same=hostname(url)===hostname(draft.url);
  next.splice(position,0,{name,url,onHome:$('onHome').checked,folder:$('folderName').value.trim(),icon:draft.icon||'',symbol:same?draft.symbol:'',favicon:same?draft.favicon:''});
  await commitPins(next);
};
$('deletePin').onclick=()=>{if(confirm('Удалить эту закладку?'))commitPins(pins.filter((_,idx)=>idx!==editing));};

function proxyUI(active){
  $('netLabel').textContent=active?(active.startsWith('https:')?'HTTPS-прокси':'SOCKS5'):'HTTPS';
  $('activeProxy').textContent='При запуске: '+(active||'системные настройки Windows')+'.';
  const [,scheme,host,port]=active.match(/^(https|socks5):\/\/(.+):(\d+)$/)||[];
  $('proxyType').value=scheme||'';$('server').hidden=!scheme;$('host').value=host||'';$('port').value=port||'443';
}
$('proxyType').onchange=e=>{$('server').hidden=!e.target.value;$('port').value=e.target.value==='socks5'?'1080':'443';};
$('proxyForm').onsubmit=e=>{
  e.preventDefault();const scheme=$('proxyType').value,host=$('host').value.trim(),port=$('port').valueAsNumber;
  if(scheme&&(!/^(?:[a-zA-Z0-9](?:[a-zA-Z0-9.-]*[a-zA-Z0-9])?|\[[\da-fA-F:]+\])$/.test(host)||!Number.isInteger(port)||port<1||port>65535)){notify('Укажите только имя сервера и порт от 1 до 65535.');return;}
  send('proxy',{value:scheme?scheme+'://'+host+':'+port:''});
};
$('install').onclick=()=>send('addExtension');$('refresh').onclick=()=>send('extensions');
function showExtensions(items){
  $('list').replaceChildren();
  if(!items.length)$('list').append(node('p','note','Расширений пока нет.'));
  for(const item of items){
    const r=node('div','row'),enabled=node('input');enabled.type='checkbox';enabled.checked=item.enabled;enabled.setAttribute('aria-label','Включено: '+item.name);
    enabled.onchange=()=>{send('toggleExtension',{extension:item.id,enabled:enabled.checked});enabled.checked=item.enabled;};
    const remove=btn('Удалить расширение',()=>{if(confirm('Удалить «'+item.name+'» из LaxSearch?'))send('removeExtension',{extension:item.id});},'trash');
    r.append(node('span','',item.name),enabled,remove);$('list').append(r);
  }
}
function receive({data:m}){
  const t=tabs.find(t=>t.id===m.id);
  switch(m.type){
    case 'sleep':if(t){t.sleeping=!!m.value;t.pendingSleep=false;renderTabs();}break;
    case 'candidates':showCandidates(m.items);break;
    case 'imported':notify('Расширение добавлено. Обновите открытые страницы.');$('candidates').hidden=true;$('found').replaceChildren();send('forgetCandidates');break;
    case 'visit':if(t&&validHTTPS(m.url))recordVisit(t,m);break;
    case 'muted':if(t){t.muted=m.value;renderTabs();}break;
    case 'zoom':if(t){t.zoom=m.percent;render();}break;
    case 'transfer':recordTransfer(m);break;
    case 'clearResult':notify(m.ok?'Данные WebView2 удалены.':'WebView2 не смог удалить данные.');break;
    case 'focusFind':if(findTab===m.id){$('findInput').focus();$('findInput').select();}break;
    case 'matches':if(findTab===m.id&&$('findInput').value)$('findCount').textContent=m.index+' / '+m.total;break;
    case 'shortcut':shortcut(m.action);break;
    case 'focusBar':$('address').focus();$('address').select();break;
    case 'network':proxyUI(m.active);break;
    case 'savedProxy':$('proxyNote').textContent=m.value===m.active?'Настройка не изменилась.':'Настройки сохранены. Закройте все окна LaxSearch и откройте его заново.';break;
    case 'extensions':showExtensions(m.items);break;
    case 'error':notify(m.message);break;
    case 'popup':if(t&&validHTTPS(m.url)&&!document.querySelector('dialog[open]'))newTab(m.url);break;
    case 'close':if(t)closeTab(t.id);break;
    case 'failed':if(t){if(t.id===active)home();else closeTab(t.id);notify('Не удалось создать вкладку. Проверьте WebView2 Runtime.');}break;
    case 'blocked':if(t){t.loading=false;render();if(t.id===active)notify('Незащищённый переход или всплывающее окно заблокировано.');}break;
    case 'loading':if(t){t.loading=m.value;render();}break;
    case 'favicon':if(t&&validHTTPS(m.src)&&hostname(m.src)===hostname(m.url)&&hostname(t.url)===hostname(m.url)){t.favicon=m.src;renderTabs();}break;
    case 'page':
      if(t&&validHTTPS(m.url)){
        if(hostname(t.url)!==hostname(m.url))t.favicon='';
        Object.assign(t,{url:m.url,title:m.title||hostname(m.url),back:m.back,forward:m.forward});render();
      }break;
  }
}
function reportHeight(){send('height',{height:Math.round($('top').getBoundingClientRect().height*devicePixelRatio)});}
