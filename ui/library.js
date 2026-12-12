'use strict';

// Tab position is independent from the persistent native controller ID.
const closed=[];
let restoring=true, drag=null, ignoreTabClick=false, findTab=0, findTimer;
function saveSession(){
  if(restoring)return;
  try{
    if(prefs.startup!=='session'||!prefs.saveHistory){localStorage.removeItem('lastSession');return;}
    const selectedIndex=tabs.indexOf(current());
    const from=Math.max(0,selectedIndex-29);
    const recent=tabs.slice(from,from+30);
    localStorage.setItem('lastSession',JSON.stringify({urls:recent.map(t=>t.committed||''),active:recent.indexOf(current())}));
  }catch{notify('Не удалось сохранить сеанс.');}
}
function startSession(){
  let session;
  if(prefs.startup==='session'&&prefs.saveHistory&&native){
    try{session=JSON.parse(localStorage.getItem('lastSession')||'null');}catch{}
  }
  if(Array.isArray(session?.urls)&&session.urls.length){
    for(const url of session.urls.slice(0,30)){
      const valid=validHTTPS(url)?url:'';
      // Restore only the selected site eagerly; background pages load on access.
      tabs.push({id:++serial,url:valid,committed:valid,deferred:!!valid,title:hostname(valid)||'Главная',back:false,forward:false,loading:false});
    }
    selectTab((tabs[session.active]||tabs[0]).id);
  }else newTab();
  restoring=false;saveSession();
}
function reopen(){
  const item=closed.shift();if(!item)return;
  newTab(item.url,Math.min(item.index,tabs.length));$('recent').disabled=!closed.length;
}
function moveTab(id,to){
  const from=tabs.findIndex(t=>t.id===id);
  if(from<0||to<0||to>=tabs.length||from===to){renderTabs();return;}
  tabs.splice(to,0,tabs.splice(from,1)[0]);renderTabs();saveSession();
  $('tabs').querySelector('[data-id="'+id+'"]')?.scrollIntoView({block:'nearest',inline:'nearest'});
}
function startDrag(e,id,el){
  if(e.button!==0||e.target.closest('button')||tabs.length<2)return;
  drag={id,el,pointer:e.pointerId,x:e.clientX,from:tabs.findIndex(t=>t.id===id),moving:false};
}
document.addEventListener('pointermove',e=>{
  if(!drag||drag.pointer!==e.pointerId)return;
  if(!drag.moving){
    if(Math.abs(e.clientX-drag.x)<6)return;
    if(!drag.el.isConnected){drag=null;return;}
    drag.el.setPointerCapture(e.pointerId);drag.el.classList.add('carried');drag.moving=true;
  }
  const track=$('tabs'),r=track.getBoundingClientRect();
  if(e.clientX<r.left+22)track.scrollLeft-=20;
  if(e.clientX>r.right-22)track.scrollLeft+=20;
  const items=[...track.children];let target=0;
  for(const item of items){
    item.classList.remove('before','after');if(item===drag.el)continue;
    const rect=item.getBoundingClientRect();if(e.clientX>rect.left+rect.width/2)target++;
  }
  drag.to=target;drag.el.style.setProperty('--shift',(e.clientX-drag.x)+'px');
  if(target!==drag.from)items[target]?.classList.add(target<drag.from?'before':'after');
});
function finishDrag(commit){
  if(!drag)return;
  const item=drag;drag=null;
  if(item.moving){
    ignoreTabClick=true;setTimeout(()=>ignoreTabClick=false,0);
    if(commit)moveTab(item.id,item.to);else renderTabs();
  }
}
document.addEventListener('pointerup',()=>finishDrag(true));
document.addEventListener('pointercancel',()=>finishDrag(false));
window.addEventListener('blur',()=>finishDrag(false));
document.addEventListener('keydown',e=>{if(e.key==='Escape')finishDrag(false);});
$('tabs').onwheel=e=>{if($('tabs').scrollWidth>$('tabs').clientWidth){e.preventDefault();$('tabs').scrollLeft+=e.deltaY||e.deltaX;}};
$('tabs').ondragstart=e=>e.preventDefault();
$('recent').onclick=reopen;
function mute(t){if(t?.url&&!t.deferred)send('mute',{id:t.id,value:!t.muted});}
function tabMenu(t){
  const index=tabs.indexOf(t);
  const bind=(id,fn,disabled=false)=>{
    $(id).disabled=disabled;$(id).onclick=()=>{$('tabMenu').close();if(tabs.includes(t))fn();};
  };
  $('tabMenuTitle').textContent=t.title;
  bind('duplicateTab',()=>newTab(t.url,index+1));
  $('toggleSound').textContent=t.muted?'Включить звук':'Отключить звук';
  bind('toggleSound',()=>mute(t),!t.url||t.deferred);
  bind('moveEarlier',()=>moveTab(t.id,index-1),index===0);
  bind('moveLater',()=>moveTab(t.id,index+1),index===tabs.length-1);
  bind('closeThis',()=>closeTab(t.id));
  bind('closeOthers',()=>{
    if(!confirm('Закрыть другие вкладки? Несохранённые данные могут быть потеряны.'))return;
    selectTab(t.id);for(const other of [...tabs])if(t!==other)closeTab(other.id);
  },tabs.length<2);
  showDialog('tabMenu');
}
const zoomSteps=[50,67,75,80,90,100,110,125,133,150,175,200,250];
function changeZoom(action){
  const t=current();if(!t?.url)return;
  const z=t.zoom||Number(prefs.defaultZoom);
  let percent=Number(prefs.defaultZoom);
  if(action==='zoomIn')percent=zoomSteps.find(n=>n>z)||250;
  if(action==='zoomOut')percent=[...zoomSteps].reverse().find(n=>n<z)||50;
  send('zoom',{id:t.id,percent});
}
$('zoomLevel').onclick=()=>changeZoom('zoomReset');
function hideFind(refocus=false){
  if(!findTab)return;clearTimeout(findTimer);
  const id=findTab;findTab=0;send('find',{id,action:'stop'});
  $('findBar').hidden=true;$('findInput').value='';$('findCount').textContent='';
  if(refocus)send('select',{id,focus:true});
}
function showFind(){
  if(!current()?.url){$('query').focus();return;}
  findTab=active;$('findBar').hidden=false;send('focusFind',{id:active});$('findInput').focus();$('findInput').select();
}
function doFind(action){
  clearTimeout(findTimer);findTimer=0;if(!findTab)return;
  const text=$('findInput').value;
  if(!text){action='stop';$('findCount').textContent='';}
  send('find',{id:findTab,action,text,sensitive:$('case').ariaPressed==='true'});
}
$('findInput').oninput=()=>{clearTimeout(findTimer);$('findCount').textContent='';findTimer=setTimeout(()=>{findTimer=0;doFind('start')},180);};
$('findInput').onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();doFind(findTimer?'start':e.shiftKey?'prev':'next');}};
$('case').onclick=()=>{$('case').ariaPressed=String($('case').ariaPressed!=='true');doFind('start');};
$('findPrev').onclick=()=>doFind(findTimer?'start':'prev');$('findNext').onclick=()=>doFind(findTimer?'start':'next');
$('closeFind').onclick=()=>hideFind(true);
$('menuFind').onclick=()=>{$('settings').close();setTimeout(showFind,15);};
$('menuMute').onclick=()=>{mute(current());$('settings').close();};

// The home store is intentionally kept compatible with 0.1. Visits and finished
// downloads have their own stores so independent writes never overwrite other rows.
async function logTx(kind,mode,work){
  const connection=await db;
  return new Promise((resolve,reject)=>{
    const tx=connection.transaction(kind,mode),store=tx.objectStore(kind);let response;
    tx.oncomplete=()=>resolve(response);tx.onabort=()=>reject(tx.error);
    work(store,v=>response=v);
  });
}
function storeRow(kind,row){return logTx(kind,'readwrite',s=>s.put(row));}
function dropRows(kind,rows){return logTx(kind,'readwrite',s=>{for(const r of rows)s.delete(r.key);});}
function getRows(kind){return logTx(kind,'readonly',(s,done)=>{const req=s.index('time').getAll();req.onsuccess=()=>done(req.result.reverse());});}
function storageError(){notify('Запись локальных данных не удалась. Проверьте место на диске.');}
async function trimVisits(){
  if(!Number(prefs.retention))return;
  const threshold=Date.now()-Number(prefs.retention)*86400000;
  await logTx('visits','readwrite',s=>{
    const cursor=s.index('time').openCursor(IDBKeyRange.upperBound(threshold));
    cursor.onsuccess=()=>{const c=cursor.result;if(c){c.delete();c.continue();}};
  });
}
function paneOpen(name){return $('settings').open&&!$(name).hidden;}
function recordVisit(t,msg){
  if(msg.same&&msg.url===t.committed)return;
  t.committed=msg.url;saveSession();
  if(!prefs.saveHistory)return;
  const item={key:crypto.randomUUID(),time:Date.now(),url:msg.url,title:(msg.title||hostname(msg.url)).slice(0,240)};
  storeRow('visits',item).then(()=>{if(paneOpen('history'))refreshVisits();}).catch(storageError);
}
let visits=[],visitLimit=80,visitEpoch=0;
async function refreshVisits(){
  const epoch=++visitEpoch;
  try{const rows=await getRows('visits');if(epoch!==visitEpoch||!paneOpen('history'))return;visits=rows;renderVisits();}catch{storageError();}
}
const dateLabel=time=>new Date(time).toLocaleDateString('ru-RU',{day:'numeric',month:'long',year:'numeric'});
const timeLabel=time=>new Date(time).toLocaleTimeString('ru-RU',{hour:'2-digit',minute:'2-digit'});
const matches=(q,...fields)=>fields.join(' ').toLocaleLowerCase().includes(q.trim().toLocaleLowerCase());
function visitFilter(){
  const period=$('period').value;
  const threshold=period==='today'?new Date().setHours(0,0,0,0):period==='hour'?Date.now()-3600000:Number(period)?Date.now()-86400000*Number(period):0;
  return visits.filter(row=>row.time>=threshold&&matches($('historyQ').value,row.title,row.url));
}
function linkRow(title,detail,action){
  const link=btn(title,action);link.className='itemLink';link.title=detail;
  link.replaceChildren(node('strong','',title),node('small','',detail));return link;
}
function openFromPanel(url,newPage){
  $('settings').close();if(newPage)newTab(url);else openSite(url);
}
function renderVisits(){
  const rows=visitFilter();const list=$('visits');list.replaceChildren();
  $('countVisits').textContent='Посещений: '+rows.length;
  $('historyOff').hidden=prefs.saveHistory;
  $('clearVisits').textContent=$('historyQ').value.trim()||$('period').value!=='0'?'Удалить найденные':'Очистить историю';
  $('clearVisits').disabled=!rows.length;$('showMore').hidden=visitLimit>=rows.length;
  if(!rows.length)list.append(node('p','empty',visits.length?'Ничего не найдено':'Здесь появятся посещённые страницы.'));
  let previous='';
  for(const visit of rows.slice(0,visitLimit)){
    const day=dateLabel(visit.time);
    if(day!==previous){list.append(node('h3','group',day));previous=day;}
    const r=node('div','entry');
    const link=linkRow(visit.title,visit.url,()=>openFromPanel(visit.url,true));
    const star=btn('Сохранить в закладках',()=>editPin(pins.findIndex(p=>p.url===visit.url),{name:visit.title,url:visit.url,onHome:false}),'star');
    const remove=btn('Удалить посещение',()=>removeVisits([visit]),'x');
    r.append(node('time','',timeLabel(visit.time)),link,star,remove);list.append(r);
  }
}
async function removeVisits(rows){
  try{await dropRows('visits',rows);await refreshVisits();}catch{storageError();}
}
$('historyQ').oninput=$('period').onchange=()=>{visitLimit=80;renderVisits();};
$('showMore').onclick=()=>{visitLimit+=80;renderVisits();};
$('clearVisits').onclick=async()=>{
  const rows=visitFilter();
  if(!rows.length||!confirm('Удалить из локальной истории записей: '+rows.length+'? Данные WebView2 удаляются отдельно.'))return;
  const urls=new Set(rows.map(v=>v.url));
  for(let i=closed.length-1;i>=0;i--)if(urls.has(closed[i].url))closed.splice(i,1);
  $('recent').disabled=!closed.length;await removeVisits(rows);
};
function navigateBookmark(url){if(prefs.openNew)newTab(url);else openSite(url);}
function renderBookmarks(){
  const bar=$('bookmarkBar');bar.replaceChildren();bar.hidden=!prefs.bookBar;
  const folders=[...new Set(pins.map(p=>p.folder).filter(Boolean))].sort((a,b)=>a.localeCompare(b,'ru'));
  const box=$('bookFolder'),value=box.value;box.replaceChildren(new Option('Все закладки',''),new Option('На главной','home'),new Option('Без папки','none'));
  $('folders').replaceChildren();for(const f of folders){box.add(new Option(f,'folder:'+f));$('folders').append(new Option(f,f));}
  if([...box.options].some(o=>o.value===value))box.value=value;
  const books=$('books');books.replaceChildren();let count=0;
  pins.forEach((p,index)=>{
    if(prefs.bookBar){
      const b=btn(p.name,()=>navigateBookmark(p.url));b.title=p.url;
      b.onauxclick=e=>{if(e.button===1)newTab(p.url);};b.oncontextmenu=e=>{e.preventDefault();editPin(index);};bar.append(b);
    }
    if(!matches($('bookQ').value,p.name,p.url,p.folder||''))return;
    if(box.value==='home'&&p.onHome===false||box.value==='none'&&p.folder||box.value.startsWith('folder:')&&box.value.slice(7)!==p.folder)return;
    const r=node('div','entry');count++;
    const info=(p.folder?p.folder+' · ':'')+p.url;
    const link=linkRow(p.name,info,()=>openFromPanel(p.url,prefs.openNew));link.onauxclick=e=>{if(e.button===1)openFromPanel(p.url,true);};
    const toggle=btn(p.onHome===false?'Показать на главной':'Скрыть с главной',()=>{
      const next=pins.slice();next[index]={...p,onHome:p.onHome===false};commitPins(next);
    },'home');toggle.ariaPressed=String(p.onHome!==false);
    r.append(link,toggle,btn('Редактировать '+p.name,()=>editPin(index),'edit'),btn('Удалить закладку',()=>{
      if(confirm('Удалить «'+p.name+'»?'))commitPins(pins.filter((_,idx)=>idx!==index));
    },'trash'));
    books.append(r);
  });
  $('countBooks').textContent='Закладок: '+count;
  if(!count)books.append(node('p','empty','Нет подходящих закладок.'));
}
$('bookQ').oninput=$('bookFolder').onchange=renderBookmarks;
$('addBookmark').onclick=()=>editPin(-1,{onHome:false,folder:$('bookFolder').value.startsWith('folder:')?$('bookFolder').value.slice(7):''});

const running=new Map(),sessionFiles=new Map();
let files=[];
function recordTransfer(m){
  const row={...m,time:running.get(m.key)?.time||Date.now()};
  if(['running','paused'].includes(row.status))running.set(row.key,row);
  else{
    running.delete(row.key);sessionFiles.set(row.key,row);
    if(prefs.saveDownloads)storeRow('files',row).then(()=>{
      if(paneOpen('downloads'))files.unshift(row);
      sessionFiles.delete(row.key);
    }).catch(storageError);
  }
  $('showTransfers').classList.toggle('busy',running.size>0);
  if(paneOpen('downloads'))renderTransfers();
}
const fileSize=n=>n>1048576?(n/1048576).toFixed(1)+' МБ':n>1024?Math.round(n/1024)+' КБ':Math.max(n,0)+' Б';
const statusLabels={running:'Загрузка',paused:'Приостановлено',complete:'Завершено',failed:'Прервано',cancelled:'Отменено'};
function fileRows(){return [...new Map([...files,...sessionFiles.values()].map(v=>[v.key,v])).values()].sort((a,b)=>b.time-a.time);}
function renderTransfers(){
  const list=$('transfers');list.replaceChildren();
  $('nativeDownloads').disabled=!current()?.url;
  const ends=fileRows();$('clearTransfers').disabled=!ends.length;
  for(const item of [...running.values(),...ends]){
    const r=node('div','entry');const body=node('div','itemLink');
    body.append(node('strong','',item.name||'Загрузка файла'));
    body.append(node('small','',[statusLabels[item.status],fileSize(item.done)+(item.total>0?' из '+fileSize(item.total):''),item.host,dateLabel(item.time)].filter(Boolean).join(' · ')));
    r.append(body);
    if(running.has(item.key)){
      const p=node('progress');if(item.total>0){p.max=item.total;p.value=Math.min(item.done,item.total);}body.append(p);
      const action=a=>send('transferAction',{key:item.key,action:a});
      const paused=item.status==='paused';
      r.append(btn(paused?'Продолжить':'Пауза',()=>action(paused?'resume':'pause')),btn('Отменить загрузку',()=>{if(confirm('Отменить загрузку?'))action('cancel');},'x'));
    }else r.append(btn('Убрать запись',()=>dropFiles([item]),'x'));
    list.append(r);
  }
  if(!list.children.length)list.append(node('p','empty','Список загрузок пуст.'));
}
async function dropFiles(rows){
  try{
    await dropRows('files',rows);
    const keys=new Set(rows.map(x=>x.key));keys.forEach(k=>sessionFiles.delete(k));files=files.filter(x=>!keys.has(x.key));renderTransfers();
  }catch{storageError();}
}
$('clearTransfers').onclick=()=>{if(confirm('Очистить список? Загруженные файлы останутся на диске.'))dropFiles(fileRows());};
$('nativeDownloads').onclick=()=>{$('settings').close();setTimeout(()=>send('showDownloads',{id:active}),80);};
setInterval(()=>{if(running.size&&paneOpen('downloads'))send('transferStatus');},850);

const toggles=['captions','showPins','openNew','bookBar','homeButton','scripts','saveHistory','saveDownloads','noPopups','quiet','location','media','glass'];
const prefsFields=['startup','defaultZoom','retention','tracking','fit','sleepSeconds','density','focal','corners'];
function nativePreferences(){
  const {scripts,tracking,noPopups,quiet,location,media,defaultZoom}=prefs;
  send('preferences',{economy:Number(prefs.sleepSeconds)>0,scripts,tracking,noPopups,quiet,location,media,zoom:Number(defaultZoom)});
}
function paintPrefs(){
  for(const key of toggles)$(key).checked=!!prefs[key];
  for(const key of prefsFields)$(key).value=String(prefs[key]);
  $('startup').disabled=!prefs.saveHistory;
  $('searchProvider').value=prefs.engine;$('home').hidden=!prefs.homeButton;
  $('pageActions').hidden=!current()?.url;
  $('menuMute').textContent=current()?.muted?'Включить звук':'Отключить звук';
}
// Avoid keeping a second, in-memory copy of the user's history when hidden.
function releaseLists(except){
  if(except!=='history'){visitEpoch++;visitLimit=80;visits=[];$('visits').replaceChildren();}
  if(except!=='downloads'){files=[];$('transfers').replaceChildren();}
  if(except!=='extensions'&&!$('candidates').hidden){
    $('candidates').hidden=true;$('found').replaceChildren();send('forgetCandidates');
  }
}
$('settings').addEventListener('close',()=>releaseLists(''));
function paneChanged(key){
  releaseLists(key);paintPrefs();
  if(key==='history'){refreshVisits();$('historyQ').focus();}
  if(key==='bookmarks'){renderBookmarks();$('bookQ').focus();}
  if(key==='downloads'){send('transferStatus');getRows('files').then(rows=>{if(paneOpen('downloads')){files=rows;renderTransfers();}}).catch(storageError);}
}
$('searchProvider').replaceChildren(...[...$('engine').options].map(o=>o.cloneNode(true)));
$('searchProvider').onchange=e=>{$('engine').value=e.target.value;prefs.engine=e.target.value;persist();};
for(const n of zoomSteps)$('defaultZoom').add(new Option(n+'%',n));
for(const key of [...toggles,...prefsFields])$(key).onchange=e=>{
  const value=toggles.includes(key)?e.target.checked:e.target.value;
  if(key==='retention'&&Number(value)&&(Number(prefs.retention)===0||Number(value)<Number(prefs.retention))&&!confirm('Удалить записи старше выбранного срока?')){paintPrefs();return;}
  prefs[key]=value;
  if(key==='saveHistory'&&!value){prefs.startup='home';closed.length=0;$('recent').disabled=true;}
  if(key==='defaultZoom')for(const t of tabs)t.zoom=Number(value);
  if(key==='retention')trimVisits().catch(storageError);
  paintPrefs();persist();nativePreferences();saveSession();
  if(['glass','fit','captions','showPins','corners','density','focal'].includes(key))wallpaper();
  if(key==='sleepSeconds'){for(const t of tabs)if(t.id!==active){t.hiddenSince=Date.now();if(t.sleeping||t.pendingSleep)send('wake',{id:t.id});}}
  if(key==='bookBar')renderBookmarks();
  render();
};
$('deleteWall').onclick=async()=>{
  if(!confirm('Убрать своё изображение из LaxSearch? Исходный файл останется на диске.'))return;
  try{await storage('wall',null);setWallBlob(null);chooseScene('alpine');}catch{storageError();}
};
all('[data-clear]').forEach(button=>button.onclick=()=>{
  const names={cache:'кеш',history:'историю посещений движка',site:'данные сайтов и cookie (потребуется снова войти на сайты)',downloads:'журнал загрузок движка без удаления файлов'};
  const kind=button.dataset.clear;if(confirm('Удалить '+names[kind]+' из профиля WebView2?'))send('clearProfile',{kind});
});
for(const [id,pane] of [['showHistory','history'],['allBookmarks','bookmarks'],['showTransfers','downloads']])$(id).onclick=()=>showPane(pane);
const keys=[
  ['Вкладка: открыть / закрыть','Ctrl+T / Ctrl+W'],['Вернуть закрытую вкладку','Ctrl+Shift+T'],
  ['Следующая / предыдущая','Ctrl+Tab / Ctrl+Shift+Tab'],['Переместить влево / вправо','Ctrl+Shift+PgUp / PgDn'],
  ['Адресная строка','Ctrl+L'],['Найти на странице','Ctrl+F'],['Назад / вперёд','Alt+← / →'],
  ['Добавить закладку','Ctrl+D'],['Все закладки','Ctrl+Shift+B'],['История','Ctrl+H'],['Загрузки','Ctrl+J'],
  ['Масштаб / сброс','Ctrl+± / Ctrl+0'],['Звук вкладки','Ctrl+M'],['Обновить','Ctrl+R / F5'],['Главная','Alt+Home']
];
for(const [label,key] of keys){const row=node('div','row');row.append(node('span','',label),node('kbd','',key));$('shortcuts').append(row);}
native?.addEventListener('message',receive);
new ResizeObserver(reportHeight).observe($('top'));window.addEventListener('resize',reportHeight);
theme();wallpaper();paintPrefs();nativePreferences();startSession();reportHeight();send('ready');
trimVisits().catch(storageError);
Promise.all([storage('pins'),storage('wall')]).then(([saved,bg])=>{
  if(Array.isArray(saved))pins=saved;
  if(bg){setWallBlob(bg);wallpaper();}
}).catch(()=>notify('Хранилище недоступно. Проверьте права на папку профиля.')).finally(renderPins);


function checkIdleTabs(now=Date.now()){
  const timeout=Number(prefs.sleepSeconds)*1000;
  if(!timeout||running.size)return;
  for(const t of tabs){
    if(t.id===active||!t.url||t.deferred||t.sleeping||t.pendingSleep||t.loading||!t.hiddenSince)continue;
    if(now-t.hiddenSince>=timeout&&now-(t.lastTry||0)>=30000){
      t.lastTry=now;t.pendingSleep=true;send('sleep',{id:t.id});
    }
  }
}
setInterval(()=>checkIdleTabs(),5000);
$('discover').onclick=()=>{
  $('candidates').hidden=false;$('found').replaceChildren(node('p','empty','Поиск расширений…'));send('discover');
};
function showCandidates(items){
  const found=$('found');found.replaceChildren();
  if(!items.length){found.append(node('p','empty','Подходящие расширения не найдены. Можно выбрать папку вручную.'));return;}
  for(const item of items){
    const row=node('div','entry'),info=node('div','itemLink');
    info.append(node('strong','',item.name),node('small','',item.browser+' · '+item.profile+' · '+item.version),node('small','',item.id));
    const add=btn('Импортировать',()=>send('import',{key:item.key}),'','soft');
    row.append(info,add);found.append(row);
  }
}
