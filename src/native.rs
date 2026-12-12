//! Win32 message loop. The shell and remote sites run in separate WebView2
//! environments with different data directories. No remote page has a bridge.
use crate::policy;
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    env, fs,
    path::{Path, PathBuf},
    sync::mpsc,
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Interface, Result as WinResult, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

mod economy;
mod extensions;
mod tools;
mod views;
type AnyResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Controller = ICoreWebView2Controller;
type Browser = ICoreWebView2;
type Environment = ICoreWebView2Environment;
type Extension = ICoreWebView2BrowserExtension;

enum Event {
    Layout,
    Move,
    Command(Value),
    Emit(Value),
    Ready(u32, Option<Controller>),
    Extensions(Vec<Extension>),
    RefreshExtensions,
    TransferStarted(u64, ICoreWebView2DownloadOperation),
    TransferChanged(u64),
    Suspended(u32, bool),
}
thread_local! { static EVENTS:RefCell<VecDeque<Event>>=const{RefCell::new(VecDeque::new())}; }
// Only queue work inside WebView2 callbacks. Starting a nested message pump
// inside one can deadlock the renderer. No pointers arrive in window messages.
fn enqueue(hwnd: HWND, event: Event) {
    EVENTS.with(|q| q.borrow_mut().push_back(event));
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_APP + 1, WPARAM(0), LPARAM(0));
    }
}
fn emit(hwnd: HWND, event: Value) {
    enqueue(hwnd, Event::Emit(event));
}
fn read_text(get: impl FnOnce(*mut PWSTR) -> WinResult<()>) -> String {
    let mut raw = PWSTR::null();
    let _ = get(&mut raw);
    take_pwstr(raw)
}

struct View {
    controller: Controller,
    web: Browser,
}
impl View {
    unsafe fn new(controller: Controller) -> WinResult<Self> {
        controller.SetIsVisible(false)?;
        if let Ok(v4) = controller.cast::<ICoreWebView2Controller4>() {
            v4.SetAllowExternalDrop(false)?;
        }
        let web = controller.CoreWebView2()?;
        web.Settings()?.SetAreHostObjectsAllowed(false)?;
        Ok(Self { controller, web })
    }
}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
        }
    }
}

struct App {
    hwnd: HWND,
    shell: View,
    sites: Environment,
    // A parked controller keeps the extension profile live even on the home page.
    profile_view: View,
    pages: HashMap<u32, View>,
    pending: HashMap<u32, String>,
    extensions: HashMap<String, Extension>,
    candidates: Vec<crate::discover::Candidate>,
    economy: bool,
    sleep_requests: std::collections::HashSet<u32>,
    selected: u32,
    options: tools::Options,
    transfers: HashMap<u64, ICoreWebView2DownloadOperation>,
    toolbar: i32,
    proxy: String,
    prefs: PathBuf,
}
impl App {
    unsafe fn layout(&self) -> WinResult<()> {
        if IsIconic(self.hwnd).as_bool() {
            return Ok(());
        }
        let mut area = RECT::default();
        GetClientRect(self.hwnd, &mut area)?;
        if area.right <= 0 || area.bottom <= 0 {
            return Ok(());
        }
        let mut top = area;
        for (&id, page) in &self.pages {
            if id != self.selected {
                page.controller.SetIsVisible(false)?;
            }
        }
        let active = self.pages.get(&self.selected);
        if active.is_some() {
            top.bottom = self.toolbar.clamp(1, area.bottom);
        }
        self.shell.controller.SetBounds(top)?;
        self.shell.controller.SetIsVisible(true)?;
        if let Some(page) = active {
            area.top = top.bottom;
            page.controller.SetBounds(area)?;
            page.controller.SetIsVisible(true)?;
        }
        Ok(())
    }
    unsafe fn focus(&self) {
        let target = self.pages.get(&self.selected).unwrap_or(&self.shell);
        let _ = target
            .controller
            .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
    }
    unsafe fn post(&self, data: Value) {
        let _ = self
            .shell
            .web
            .PostWebMessageAsJson(&HSTRING::from(data.to_string()));
    }
    unsafe fn dispatch(&mut self, event: Event) -> AnyResult<()> {
        match event {
            Event::Layout => self.layout()?,
            Event::Move => {
                self.shell.controller.NotifyParentWindowPositionChanged()?;
                if let Some(p) = self.pages.get(&self.selected) {
                    p.controller.NotifyParentWindowPositionChanged()?;
                }
            }
            Event::Emit(data) => self.post(data),
            Event::Command(cmd) => self.command(&cmd)?,
            Event::Ready(id, controller) => {
                // A tab may have closed or received a second URL while COM was creating it.
                let Some(url) = self.pending.remove(&id) else {
                    if let Some(c) = controller {
                        let _ = c.Close();
                    }
                    return Ok(());
                };
                let Some(controller) = controller else {
                    self.post(json!({"type":"failed","id":id}));
                    return Ok(());
                };
                let result = (|| -> AnyResult<()> {
                    let page =
                        views::site(self.hwnd, &self.sites, controller, id, self.options.clone())?;
                    page.web.Navigate(&HSTRING::from(url))?;
                    self.pages.insert(id, page);
                    self.layout()?;
                    if id == self.selected {
                        self.focus();
                    }
                    Ok(())
                })();
                if result.is_err() {
                    self.post(json!({"type":"failed","id":id}));
                }
                result?;
            }
            Event::Suspended(id, ok) => self.suspended(id, ok),
            Event::RefreshExtensions => self.list_extensions()?,
            Event::TransferStarted(key, transfer) => {
                self.transfers.insert(key, transfer);
                self.transfer_changed(key);
            }
            Event::TransferChanged(key) => self.transfer_changed(key),
            Event::Extensions(items) => self.show_extensions(items),
        }
        Ok(())
    }
    unsafe fn command(&mut self, cmd: &Value) -> AnyResult<()> {
        let id = cmd["id"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(0);
        let op = cmd["op"].as_str().unwrap_or("");
        match op {
            "preferences" | "clearProfile" | "transferStatus" | "transferAction" | "focusFind"
            | "zoom" | "mute" | "find" | "showDownloads" => self.tools_command(op, id, cmd)?,
            "ready" => {
                self.post(json!({"type":"network","active":self.proxy}));
            }
            "height" => {
                if let Some(h) = cmd["height"].as_i64() {
                    self.toolbar = h.clamp(50, 750) as i32;
                    self.layout()?;
                }
            }
            "sleep" => self.sleep(id),
            "wake" => self.wake(id),
            "select" => {
                self.selected = id;
                if self.sleep_requests.contains(&id) {
                    self.wake(id);
                }
                self.layout()?;
                if cmd["focus"] == true {
                    self.focus();
                }
            }
            "close" => {
                self.pending.remove(&id);
                self.sleep_requests.remove(&id);
                self.pages.remove(&id);
                if self.selected == id {
                    self.selected = 0;
                    self.layout()?;
                }
            }
            "open" if id != 0 => {
                let url = cmd["url"].as_str().unwrap_or("");
                if !policy::site_url(url) {
                    return Err("Разрешены только адреса HTTPS.".into());
                }
                if let Some(page) = self.pages.get(&id) {
                    page.web.Navigate(&HSTRING::from(url))?;
                    if self.selected == id {
                        self.focus();
                    }
                } else if self.pending.insert(id, url.to_owned()).is_none() {
                    let hwnd = self.hwnd;
                    let ready = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                        move |status, value| {
                            let controller = if status.is_ok() { value } else { None };
                            if let Some(c) = &controller {
                                let _ = c.SetIsVisible(false);
                            }
                            enqueue(hwnd, Event::Ready(id, controller));
                            Ok(())
                        },
                    ));
                    if let Err(e) = self.sites.CreateCoreWebView2Controller(self.hwnd, &ready) {
                        self.pending.remove(&id);
                        self.post(json!({"type":"failed","id":id}));
                        return Err(e.into());
                    }
                }
            }
            "back" | "forward" | "reload" | "stop" => {
                if let Some(page) = self.pages.get(&id) {
                    match op {
                        "back" => page.web.GoBack()?,
                        "forward" => page.web.GoForward()?,
                        "stop" => page.web.Stop()?,
                        _ => page.web.Reload()?,
                    }
                }
            }
            "focusBar" => {
                self.shell
                    .controller
                    .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
                self.post(json!({"type":"focusBar"}));
            }
            "proxy" => {
                let proxy = cmd["value"].as_str().ok_or("Нужен адрес прокси.")?;
                policy::save(&self.prefs, proxy)?;
                self.post(json!({"type":"savedProxy","value":proxy,"active":self.proxy}));
            }
            "forgetCandidates" => self.candidates = Vec::new(),
            "discover" => self.find_candidates(),
            "import" => self.import_candidate(cmd)?,
            "extensions" => self.list_extensions()?,
            "addExtension" => self.add_extension()?,
            "removeExtension" | "toggleExtension" => self.update_extension(cmd)?,
            "frame" => {
                if let Some(color) = cmd["color"].as_u64() {
                    let color = color as u32 & 0x00ff_ffff;
                    let _ = DwmSetWindowAttribute(
                        self.hwnd,
                        DWMWA_CAPTION_COLOR,
                        (&color as *const u32).cast(),
                        4,
                    );
                    let dark = BOOL::from(cmd["dark"] == true);
                    let _ = DwmSetWindowAttribute(
                        self.hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE,
                        (&dark as *const BOOL).cast(),
                        4,
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }
}

unsafe fn environment(folder: &Path, args: &str, extensions: bool) -> AnyResult<Environment> {
    let options = CoreWebView2EnvironmentOptions::default();
    options.set_additional_browser_arguments(args.to_owned());
    options.set_are_browser_extensions_enabled(extensions);
    options.set_language("ru-RU".to_owned());
    let options: ICoreWebView2EnvironmentOptions = options.into();
    let (tx, rx) = mpsc::channel();
    let handler =
        CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |hr, env| {
            let _ = tx.send(hr.and_then(|_| env.ok_or_else(|| E_POINTER.into())));
            Ok(())
        }));
    CreateCoreWebView2EnvironmentWithOptions(
        PCWSTR::null(),
        &HSTRING::from(folder.as_os_str()),
        &options,
        &handler,
    )?;
    Ok(wait_with_pump(rx)??)
}
unsafe fn controller(env: &Environment, hwnd: HWND) -> AnyResult<Controller> {
    let (tx, rx) = mpsc::channel();
    let handler =
        CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr, view| {
            let _ = tx.send(hr.and_then(|_| view.ok_or_else(|| E_POINTER.into())));
            Ok(())
        }));
    env.CreateCoreWebView2Controller(hwnd, &handler)?;
    Ok(wait_with_pump(rx)??)
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => enqueue(hwnd, Event::Layout),
        WM_MOVE => enqueue(hwnd, Event::Move),
        WM_DPICHANGED => {
            let area = &*(l.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            enqueue(hwnd, Event::Layout);
        }
        WM_GETMINMAXINFO => {
            let m = &mut *(l.0 as *mut MINMAXINFO);
            let dpi = GetDpiForWindow(hwnd).max(96) as i32;
            m.ptMinTrackSize = POINT {
                x: 600 * dpi / 96,
                y: 420 * dpi / 96,
            };
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn start() -> AnyResult<()> {
    let root = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("Нет папки LOCALAPPDATA")?)
        .join("LaxSearch");
    fs::create_dir_all(&root)?;
    let prefs = root.join("network.txt");
    let proxy = policy::load(&prefs)?;
    let args = policy::args(&proxy).ok_or("Ошибка прокси")?;
    let ui = env::current_exe()?
        .parent()
        .ok_or("Не удалось найти программу")?
        .join("ui");
    for file in [
        "index.html",
        "app.js",
        "style.css",
        "mark.svg",
        "library.js",
        "alpine.webp",
    ] {
        if !ui.join(file).is_file() {
            return Err(format!("Нет файла ui\\{file}.").into());
        }
    }
    let instance = HINSTANCE(GetModuleHandleW(None)?.0);
    let class = w!("LaxSearchWindow");
    let wc = WNDCLASSW {
        hInstance: instance,
        lpfnWndProc: Some(window_proc),
        lpszClassName: class,
        hIcon: LoadIconW(Some(instance), PCWSTR(101usize as *const u16)).unwrap_or_default(),
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(windows::core::Error::from_thread().into());
    }
    let hwnd = CreateWindowExW(
        Default::default(),
        class,
        w!("LaxSearch"),
        WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        None,
        None,
        Some(instance),
        None,
    )?;
    let shell_env = environment(&root.join("Shell"), &args, false)?;
    let shell = views::shell(hwnd, &shell_env, controller(&shell_env, hwnd)?, &ui)?;
    let sites = environment(&root.join("Web"), &args, true)?;
    let profile_view = View::new(controller(&sites, hwnd)?)?;
    profile_view.web.Settings()?.SetIsWebMessageEnabled(false)?;
    if let Ok(engine) = profile_view.web.cast::<ICoreWebView2_19>() {
        let _ = engine.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
    }
    let mut app = App {
        hwnd,
        shell,
        sites,
        profile_view,
        pages: HashMap::new(),
        pending: HashMap::new(),
        extensions: HashMap::new(),
        candidates: Vec::new(),
        economy: true,
        sleep_requests: Default::default(),
        selected: 0,
        options: Default::default(),
        transfers: HashMap::new(),
        toolbar: 100,
        proxy,
        prefs,
    };
    app.layout()?;
    app.shell.web.Navigate(&HSTRING::from(policy::SHELL_URL))?;
    let _ = ShowWindow(hwnd, SW_SHOWMAXIMIZED);
    app.focus();
    loop {
        let mut msg = MSG::default();
        match GetMessageW(&mut msg, None, 0, 0).0 {
            -1 => return Err(windows::core::Error::from_thread().into()),
            0 => break,
            _ => {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        while let Some(event) = EVENTS.with(|q| q.borrow_mut().pop_front()) {
            if let Err(e) = app.dispatch(event) {
                app.post(json!({"type":"error","message":e.to_string()}));
            }
        }
    }
    Ok(())
}
pub fn run() -> AnyResult<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = start();
        CoUninitialize();
        result
    }
}
