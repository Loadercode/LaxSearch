"""Offline smoke test of the actual application shell. The COM boundary is mocked."""
import base64, os
from pathlib import Path
from urllib.parse import urlparse
from playwright.sync_api import sync_playwright, expect

ROOT=Path(__file__).resolve().parents[1]
URL='https://ui.laxsearch.invalid/index.html'
# Two frames, two palette entries, indefinite loop; never converted to a still.
GIF=bytes.fromhex('47494638396101000100800000000000ffffff21ff0b4e45545343415045322e300301000000'
                  '21f904000a0000002c0000000001000100000202440100'
                  '21f904000a0000002c00000000010001000002024c01003b')
requests=[]
errors=[]
def route(handler):
    url=urlparse(handler.request.url)
    if url.hostname=='ui.laxsearch.invalid':
        path=ROOT/'ui'/Path(url.path).name
        if path.is_file():
            return handler.fulfill(path=path)
    requests.append(handler.request.url)
    return handler.fulfill(status=200,body=GIF,content_type='image/gif')

with sync_playwright() as driver:
    browser=driver.chromium.launch(executable_path=os.getenv('CHROMIUM') or None,headless=True)
    page=browser.new_page(viewport={'width':1440,'height':900},locale='ru-RU')
    page.set_default_timeout(4000)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.route('**/*',route)
    page.add_init_script("""
      window.commands=[];
      // Record the automatic favicon URL without relying on the browser test
      // runner exposing /favicon.ico requests, or contacting any external site.
      window.iconRequests=[];
      const source=Object.getOwnPropertyDescriptor(HTMLImageElement.prototype,'src');
      Object.defineProperty(HTMLImageElement.prototype,'src',{...source,set(value){
        if(value.startsWith('https://')&&value.endsWith('/favicon.ico')){
          window.iconRequests.push(value);value='https://ui.laxsearch.invalid/mark.svg';
        }
        source.set.call(this,value);
      }});
      window.chrome=window.chrome||{};
      const bridge=new EventTarget();
      window.chrome.webview=bridge;
      bridge.postMessage=(msg)=>window.commands.push(msg);
      window.fromHost=(m)=>bridge.dispatchEvent(new MessageEvent('message',{data:m}));
    """)
    def wait(expr,arg=None):
        for i in range(120):
            if page.evaluate(expr,arg):return
            page.wait_for_timeout(30)
        raise AssertionError(expr)
    def click(selector):page.locator(selector).first.click()
    def cmd(op):return page.evaluate('(op) => commands.filter(x=>x.op===op).at(-1)',op)
    def emit(m):page.evaluate('(m)=>fromHost(m)',m)
    def start():
        page.goto(URL);expect(page.locator('#addPin')).to_be_visible()
        expect(page.locator('.tab')).to_have_count(1)
        assert page.locator('.tab span').inner_text()=='Главная'
        assert cmd('select')['id']==0
    start()
    assert not requests and not page.evaluate('iconRequests'),requests
    assert cmd('height')['height']==88
    print('PASS: home, height, no external requests by starter tiles')
    click('#new');expect(page.locator('.tab')).to_have_count(2)
    page.fill('#address','http://example.org/');page.press('#address','Enter')
    go=cmd('open');assert go['url']=='https://example.org/'
    emit({'type':'page','id':go['id'],'url':go['url'],'back':True,'forward':False,'title':'<img src=x onerror=alert(1)>'})
    assert not page.locator('.tab [onerror]').count()
    assert page.locator('#back').is_enabled()
    click('#back');assert cmd('back')['id']==go['id']
    click('#pin');expect(page.locator('#bookmark')).to_be_visible()
    page.fill('#pinName','Пример');click('#savePin');expect(page.locator('#bookmark')).not_to_be_visible()
    wait("id=>commands.filter(x=>x.op==='select').at(-1).id===id", arg=go['id'])
    click('.tab[aria-selected=true] button');click('.tab button')
    expect(page.locator('.tab')).to_have_count(1)
    expect(page.locator('#query')).to_be_visible()
    assert cmd('select')['id']==0
    emit({'type':'page','id':go['id'],'url':go['url'],'title':'stale'})
    assert page.locator('.tab span').inner_text()=='Главная'
    assert 'https://example.org/favicon.ico' in page.evaluate('iconRequests')
    print('PASS: http upgrade, untrusted title, pin, favicon, close last, stale event')
    click('#customize')
    click('[title="Сиреневый вечер"]');click('[title="Лаванда"]')
    page.locator('#wallFile').set_input_files({'name':'wall.gif','mimeType':'image/gif','buffer':GIF})
    expect(page.locator('#scene')).to_have_text('Свой фон')
    page.locator('#settings .dismiss').last.click()
    click('[title="Изменить: Пример"]')
    page.locator('#iconFile').set_input_files({'name':'icon.gif','mimeType':'image/gif','buffer':GIF})
    expect(page.locator('#iconPreview img')).to_have_count(1)
    click('#earlier');click('#savePin');expect(page.locator('#bookmark')).not_to_be_visible()
    start();expect(page.locator('#scene')).to_have_text('Свой фон')
    assert page.locator('#pins .caption').nth(4).inner_text()=='Пример'
    assert page.locator('#pins .tile img').first.get_attribute('src').startswith('data:image/gif;')
    assert page.locator('#base').input_value()=='#241d37'
    assert page.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--wall')").startswith('url("blob:')
    assert page.evaluate("async()=>[...(new Uint8Array(await (await storage('wall')).arrayBuffer()))]")==list(GIF)
    print('PASS: wallpaper GIF, palette, pin reordering and custom icon survive restart')
    click('#net');emit({'type':'network','active':''})
    page.select_option('#proxyType','https');page.fill('#host','p.example.org');click('#proxyForm button')
    assert cmd('proxy')['value']=='https://p.example.org:443'
    page.select_option('#proxyType','socks5');click('#proxyForm button');assert cmd('proxy')['value']=='socks5://p.example.org:1080'
    page.fill('#host','bad user@host');click('#proxyForm button');assert cmd('proxy')['value']=='socks5://p.example.org:1080'
    click('[data-pane="extensions"]');assert cmd('extensions')
    emit({'type':'extensions','items':[{'id':'abc','name':'Test','enabled':True}]})
    click('#list input');assert cmd('toggleExtension')['enabled'] is False
    page.once('dialog',lambda d:d.accept());click('#list button');assert cmd('removeExtension')['extension']=='abc'
    click('#install');assert cmd('addExtension')
    page.locator('#settings .dismiss').first.click()
    print('PASS: UI sends validated proxy and extension commands (mock WebView2)')
    click('#addPin');page.fill('#pinName','Example');page.fill('#pinURL','javascript:alert(1)');click('#savePin')
    expect(page.locator('#bookmark')).to_be_visible()
    page.locator('#bookmark .dismiss').click()
    page.select_option('#engine','google');page.fill('#query','привет мир');page.press('#query','Enter')
    assert cmd('open')['url'].startswith('https://www.google.com/search?q=%D0')
    t=cmd('open')['id'];emit({'type':'popup','id':t,'url':'https://example.net/'})
    expect(page.locator('.tab')).to_have_count(2)
    click('#home')
    emit({'type':'page','id':cmd('open')['id'],'url':'https://example.net/','title':'stale'})
    expect(page.locator('#query')).to_be_visible()
    print('PASS: invalid scheme rejected, UTF-8 search, popup and home')
    page.set_viewport_size({'width':600,'height':400})
    for selector in ['#address','#options','#query','#customize','#addPin']:
        box=page.locator(selector).bounding_box();assert box and box['x']+box['width']<=600 and box['y']+box['height']<=400,(selector,box)
    assert not errors,errors
    print('PASS: narrow layout, no JS errors')
    page.set_viewport_size({'width':1440,'height':900})
    def dismiss():click('#settings .heading .dismiss')
    def pane(name):click('[data-pane="'+name+'"]')
    def stop():
        emit({'type':'loading','id':cmd('open')['id'],'value':False})
    def go(host,title):
        url='https://'+host+'.example.org/'
        page.fill('#address',url);page.press('#address','Enter')
        id=cmd('open')['id'];assert cmd('open')['url']==url
        emit({'type':'page','id':id,'url':url,'title':title});stop()
        emit({'type':'visit','id':id,'url':url,'title':title})
        emit({'type':'visit','id':id,'url':url,'title':title,'same':True})
        return id
    def order():return page.locator('.tab').evaluate_all('els=>els.map(e=>Number(e.dataset.id))')
    start()
    a=go('alpha','Разработка');click('#new');b=go('beta','Путешествие');click('#new');c=go('gamma','Чтение')
    assert order()==[a,b,c]
    first=page.locator('.tab').nth(0).bounding_box();last=page.locator('.tab').nth(2).bounding_box()
    page.mouse.move(first['x']+42,first['y']+12);page.mouse.down()
    page.mouse.move(last['x']+last['width']-44,last['y']+12,steps=25);page.mouse.up()
    assert order()==[b,c,a],order()
    assert cmd('select')['id']==c and page.locator('.tab[aria-selected=true]').get_attribute('data-id')==str(c)
    page.keyboard.press('Control+Shift+PageUp')
    assert order()==[c,b,a],order()
    page.locator('.tab').first.click(button='right');click('#moveLater');assert order()==[b,c,a]
    click('.tab[aria-selected=true] button');assert order()==[b,a]
    page.keyboard.press('Control+Shift+t');reopened=cmd('open')
    assert reopened['id'] not in [a,b,c] and reopened['url']=='https://gamma.example.org/'
    assert order()==[b,reopened['id'],a]
    stop()
    print('PASS: pointer tab drag, retained active controller, keyboard reorder, menu, close + reopen')
    page.set_viewport_size({'width':1440,'height':88})
    assert page.locator('#top').bounding_box()['height']==88
    page.keyboard.press('Control+f')
    wait('()=>commands.filter(x=>x.op==="height").at(-1).height>88')
    page.set_viewport_size({'width':1440,'height':cmd('height')['height']})
    page.fill('#findInput','слово')
    wait("commands.some(x=>x.op==='find'&&x.text==='слово')")
    emit({'type':'matches','id':reopened['id'],'total':8,'index':2});expect(page.locator('#findCount')).to_have_text('2 / 8')
    click('#findNext');assert cmd('find')['action']=='next'
    click('#closeFind');assert cmd('find')['action']=='stop'
    page.set_viewport_size({'width':1440,'height':900})
    page.keyboard.press('Control+=');assert cmd('zoom')['percent']==110
    emit({'type':'zoom','id':reopened['id'],'percent':110});click('#zoomLevel');assert cmd('zoom')['percent']==100
    page.keyboard.press('Control+m');assert cmd('mute')['value'] is True
    print('PASS: native find, zoom and mute commands + returned state')
    click('#showHistory');expect(page.locator('#visits .entry')).to_have_count(3)
    dismiss();start()
    page.keyboard.press('Control+h');expect(page.locator('#visits .entry')).to_have_count(3)
    page.fill('#historyQ','ПУТЕШЕСТВИЕ');expect(page.locator('#visits .entry')).to_have_count(1)
    page.select_option('#period','hour');click('[title="Удалить посещение"]');expect(page.locator('#visits .entry')).to_have_count(0)
    page.fill('#historyQ','');expect(page.locator('#visits .entry')).to_have_count(2)
    page.fill('#historyQ','alpha.example');page.once('dialog',lambda d:d.accept());click('#clearVisits')
    expect(page.locator('#visits .entry')).to_have_count(0)
    page.fill('#historyQ','');expect(page.locator('#visits .entry')).to_have_count(1)
    assert 'Чтение' in page.locator('#visits').inner_text()
    page.once('dialog',lambda d:d.accept());click('#clearVisits');expect(page.locator('#visits .entry')).to_have_count(0)
    pane('privacy');click('#saveHistory');page.select_option('#tracking','strict');click('#quiet')
    assert cmd('preferences')['quiet'] and cmd('preferences')['tracking']=='strict'
    page.once('dialog',lambda d:d.accept());click('[data-clear=cache]');assert cmd('clearProfile')['kind']=='cache'
    pane('general');expect(page.locator('#startup')).to_be_disabled();dismiss()
    go('private','Нет записи');click('#showHistory')
    expect(page.locator('#historyOff')).to_be_visible()
    assert not page.evaluate("async()=> (await getRows('visits')).length")
    pane('privacy');click('#saveHistory');dismiss();click('#home')
    print('PASS: persistent visits, same-URL dedupe, search, period, single + filtered + full delete, history off, privacy commands')
    click('#allBookmarks');click('#addBookmark')
    page.fill('#pinName','Статья');page.fill('#pinURL','docs.example.org');page.fill('#folderName','Справка')
    click('#savePin');expect(page.locator('#bookmark')).not_to_be_visible()
    page.select_option('#bookFolder','folder:Справка')
    expect(page.locator('#books .entry')).to_have_count(1)
    click('#books [title="Показать на главной"]');expect(page.locator('#books [title="Скрыть с главной"]')).to_have_count(1)
    pane('general');click('#bookBar');dismiss();expect(page.locator('#bookmarkBar')).to_be_visible()
    expect(page.locator('#pins .caption').last).to_have_text('Добавить')
    assert 'Статья' in page.locator('#pins').inner_text()
    start();click('#allBookmarks');page.fill('#bookQ','Справка');expect(page.locator('#books .entry')).to_have_count(1)
    page.once('dialog',lambda d:d.accept());click('#books [title="Удалить закладку"]');expect(page.locator('#books .entry')).to_have_count(0)
    pane('general');click('#bookBar');dismiss()
    print('PASS: saved bookmark folders, filtering, home toggle, bookmark bar and deletion')
    click('#addons');click('#discover');assert cmd('discover') and not cmd('import')
    emit({'type':'candidates','items':[{'key':7,'name':'Тест','browser':'Edge','version':'1.4','id':'a'*32,'profile':'Default'}]})
    assert 'Edge · Default · 1.4' in page.locator('#found').inner_text()
    click('#found button');assert cmd('import')=={'op':'import','key':7}
    emit({'type':'imported'});expect(page.locator('#candidates')).not_to_be_visible()
    pane('general');page.select_option('#sleepSeconds','30');assert cmd('preferences')['economy']
    dismiss()
    a=go('one','Один');click('#new');b=go('two','Два')
    transfer={'type':'transfer','key':'42','name':'test.zip','status':'running','done':400,'total':1024,'host':'example.org'}
    emit(transfer)
    page.evaluate('checkIdleTabs(Date.now()+36000)');assert not cmd('sleep')
    click('#showTransfers');expect(page.locator('#transfers progress')).to_be_visible();click('#transfers .entry button')
    assert cmd('transferAction')=={'op':'transferAction','key':'42','action':'pause'}
    emit({**transfer,'status':'paused'});click('#transfers .entry button');assert cmd('transferAction')['action']=='resume'
    emit({**transfer,'status':'complete','done':1024});dismiss()
    page.evaluate('checkIdleTabs(Date.now()+36000)');assert cmd('sleep')=={'op':'sleep','id':a}
    emit({'type':'sleep','id':a,'value':True});expect(page.locator('.tab.asleep')).to_have_count(1)
    click('.tab.asleep');assert cmd('select')['id']==a;expect(page.locator('.tab.asleep')).to_have_count(0)
    click('#options');pane('general');page.select_option('#startup','session');page.select_option('#sleepSeconds','0')
    assert not cmd('preferences')['economy'];dismiss()
    page.goto(URL);expect(page.locator('.tab')).to_have_count(2)
    assert page.evaluate("commands.filter(m=>m.op==='open').map(m=>m.url)")==['https://one.example.org/']
    click('.tab.asleep');assert cmd('open')['url']=='https://two.example.org/'
    page.keyboard.press('Control+j');expect(page.locator('#transfers .entry')).to_have_count(1)
    assert 'Завершено' in page.locator('#transfers').inner_text()
    page.once('dialog',lambda d:d.accept());click('#clearTransfers');expect(page.locator('#transfers .entry')).to_have_count(0)
    pane('general');page.select_option('#startup','home');dismiss();start()
    print('PASS: explicit extension search + import, timer sleep excludes downloads, transfer controls, persisted list, lazy restore')
    click('#customize');page.select_option('#density','compact');page.select_option('#fit','contain')
    page.select_option('#focal','top');page.select_option('#corners','square');click('#glass')
    png=base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=')
    page.locator('#wallFile').set_input_files({'name':'picture.png','mimeType':'image/png','buffer':png})
    wait("async()=>(await storage('wall')).type==='image/png'")
    start();expect(page.locator('#scene')).to_have_text('Свой фон')
    assert page.evaluate("async()=>[...(new Uint8Array(await (await storage('wall')).arrayBuffer()))]")==list(png)
    assert page.evaluate("document.getElementById('wall').style.backgroundSize")== 'contain'
    assert page.evaluate("document.body.dataset.glass==='false' && document.body.dataset.density==='compact' && document.body.dataset.corners==='square'")
    click('#customize');page.once('dialog',lambda d:d.accept());click('#deleteWall')
    expect(page.locator('#scene')).to_have_text('Сумерки')
    start();assert page.evaluate("async()=>!!(await storage('wall'))") is False
    print('PASS: uploaded PNG bytes persist, fitting, glass, density, corners and wallpaper removal')
    assert not errors,errors
    # Legacy users keep their shortcuts and custom wallpaper on first upgrade.
    old=browser.new_page(viewport={'width':960,'height':640})
    def legacy_route(handler):
        if handler.request.url==URL+'?old':
            handler.fulfill(status=200,content_type='text/html',body='<html></html>')
        else:route(handler)
    old.route('**/*',legacy_route)
    old.goto(URL+'?old')
    old.evaluate('''() => new Promise((ok,fail)=>{
      const req=indexedDB.open('LaxHome',1);
      req.onupgradeneeded=()=>req.result.createObjectStore('home');
      req.onerror=fail;
      req.onsuccess=()=>{
        const d=req.result,tx=d.transaction('home','readwrite');
        tx.objectStore('home').put([{name:'До обновления',url:'https://example.org/'}],'pins');
        tx.oncomplete=()=>{d.close();ok(true);};
      };
    })''')
    old.goto(URL);expect(old.locator('#pins .caption').first).to_have_text('До обновления')
    assert old.evaluate('async()=>(await db).version')==2
    print('PASS: existing 0.1 IndexedDB data migrates into version 2 without dropping pins')
    browser.close()

