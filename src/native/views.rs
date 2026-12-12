use super::*;

unsafe fn shortcuts(hwnd: HWND, controller: &Controller) -> WinResult<()> {
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
        args.KeyEventKind(&mut kind)?;
        if !matches!(
            kind,
            COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
        ) {
            return Ok(());
        }
        let mut key = 0;
        args.VirtualKey(&mut key)?;
        let ctrl = GetKeyState(VK_CONTROL.0.into()) < 0;
        let alt = GetKeyState(VK_MENU.0.into()) < 0;
        let shift = GetKeyState(VK_SHIFT.0.into()) < 0;
        let action = match (ctrl, alt, key) {
            (true, false, 84) if shift => "reopen",
            (true, false, 72) => "history",
            (true, false, 74) => "downloads",
            (true, false, 66) if shift => "bookmarks",
            (true, false, 70) => "find",
            (true, false, 77) => "mute",
            (true, false, 187 | 107) => "zoomIn",
            (true, false, 189 | 109) => "zoomOut",
            (true, false, 48 | 96) => "zoomReset",
            (true, false, 33) if shift => "moveLeft",
            (true, false, 34) if shift => "moveRight",
            (true, false, 33) => "prev",
            (true, false, 34) => "next",
            (true, false, 84) => "new",
            (true, false, 87) => "close",
            (true, false, 76) => "address",
            (true, false, 68) => "pin",
            (true, false, 82) | (false, false, 116) => "reload",
            (true, false, 9) if shift => "prev",
            (true, false, 9) => "next",
            (false, true, 37) => "back",
            (false, true, 39) => "forward",
            (false, true, 36) => "home",
            _ => return Ok(()),
        };
        args.SetHandled(true)?;
        emit(hwnd, json!({"type":"shortcut","action":action}));
        Ok(())
    }));
    let mut token = 0;
    controller.add_AcceleratorKeyPressed(&handler, &mut token)
}

// Block both insecure navigations and the insecure resource requests WebView2
// exposes to the host (not an OS firewall, and not a guarantee about engine traffic).
unsafe fn transport(env: &Environment, web: &Browser) -> WinResult<()> {
    let env = env.clone();
    let v22 = web.cast::<ICoreWebView2_22>()?;
    for pattern in [w!("http://*"), w!("ws://*")] {
        v22.AddWebResourceRequestedFilterWithRequestSourceKinds(
            pattern,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )?;
    }
    let mut token = 0;
    web.add_WebResourceRequested(
        &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let response = env.CreateWebResourceResponse(
                    None,
                    403,
                    w!("HTTPS required"),
                    w!("Cache-Control: no-store\r\n"),
                )?;
                args.SetResponse(&response)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    if let Ok(v18) = web.cast::<ICoreWebView2_18>() {
        v18.add_LaunchingExternalUriScheme(
            &LaunchingExternalUriSchemeEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}
pub(super) unsafe fn shell(
    hwnd: HWND,
    env: &Environment,
    controller: Controller,
    folder: &Path,
) -> WinResult<View> {
    let view = View::new(controller)?;
    let web = &view.web;
    let settings = web.Settings()?;
    settings.SetIsWebMessageEnabled(true)?;
    settings.SetAreDefaultContextMenusEnabled(false)?;
    settings.SetAreDevToolsEnabled(false)?;
    settings.SetIsZoomControlEnabled(false)?;
    settings.SetIsStatusBarEnabled(false)?;
    settings
        .cast::<ICoreWebView2Settings5>()?
        .SetIsPinchZoomEnabled(false)?;
    settings
        .cast::<ICoreWebView2Settings3>()?
        .SetAreBrowserAcceleratorKeysEnabled(false)?;
    transport(env, web)?;
    shortcuts(hwnd, &view.controller)?;
    web.cast::<ICoreWebView2_3>()?
        .SetVirtualHostNameToFolderMapping(
            w!("ui.laxsearch.invalid"),
            &HSTRING::from(folder.as_os_str()),
            COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY,
        )?;
    let mut token = 0;
    let mut loaded = false;
    web.add_NavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let uri = read_text(|ptr| args.Uri(ptr));
                if loaded || uri != policy::SHELL_URL {
                    args.SetCancel(true)?;
                } else {
                    loaded = true;
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_FrameNavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                args.SetCancel(true)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                args.SetHandled(true)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_WebMessageReceived(
        &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                if read_text(|ptr| args.Source(ptr)) != policy::SHELL_URL {
                    return Ok(());
                }
                let raw = read_text(|ptr| args.WebMessageAsJson(ptr));
                if raw.len() <= 65536 {
                    if let Ok(cmd) = serde_json::from_str::<Value>(&raw) {
                        enqueue(hwnd, Event::Command(cmd));
                    }
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    Ok(view)
}
unsafe fn state(hwnd: HWND, id: u32, web: &Browser) {
    let url = read_text(|ptr| web.Source(ptr));
    if !policy::site_url(&url) {
        return;
    }
    let title = read_text(|ptr| web.DocumentTitle(ptr))
        .chars()
        .take(240)
        .collect::<String>();
    let mut back = BOOL::default();
    let mut forward = BOOL::default();
    let _ = web.CanGoBack(&mut back);
    let _ = web.CanGoForward(&mut forward);
    emit(
        hwnd,
        json!({"type":"page","id":id,"url":url,"title":title,"back":back.as_bool(),"forward":forward.as_bool()}),
    );
}
unsafe fn record_visit(hwnd: HWND, id: u32, web: &Browser, same: bool) {
    let url = read_text(|p| web.Source(p));
    if !policy::site_url(&url) {
        return;
    }
    let title = read_text(|p| web.DocumentTitle(p))
        .chars()
        .take(240)
        .collect::<String>();
    emit(
        hwnd,
        json!({"type":"visit","id":id,"url":url,"title":title,"same":same}),
    );
}
pub(super) unsafe fn site(
    hwnd: HWND,
    env: &Environment,
    controller: Controller,
    id: u32,
    options: tools::Options,
) -> WinResult<View> {
    let view = View::new(controller)?;
    tools::setup(&view, options.clone(), hwnd, id)?;
    let gate = std::rc::Rc::new(RefCell::new(policy::VisitGate::default()));
    let start_gate = gate.clone();
    let end_gate = gate.clone();
    let web = &view.web;
    let settings = web.Settings()?;
    settings.SetIsWebMessageEnabled(false)?;
    settings.SetAreDevToolsEnabled(false)?;
    settings
        .cast::<ICoreWebView2Settings4>()?
        .SetIsPasswordAutosaveEnabled(false)?;
    transport(env, web)?;
    shortcuts(hwnd, &view.controller)?;
    let mut token = 0;
    web.add_NavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let uri = read_text(|ptr| args.Uri(ptr));
                let mut nav = 0;
                args.NavigationId(&mut nav)?;
                start_gate.borrow_mut().begin(nav);
                if !policy::site_url(&uri) {
                    args.SetCancel(true)?;
                    emit(hwnd, json!({"type":"blocked","id":id}));
                } else {
                    emit(hwnd, json!({"type":"loading","id":id,"value":true}));
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_FrameNavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let uri = read_text(|ptr| args.Uri(ptr)).to_ascii_lowercase();
                if uri.starts_with("http:") || uri.starts_with("file:") {
                    args.SetCancel(true)?;
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_NavigationCompleted(
        &NavigationCompletedEventHandler::create(Box::new(move |web, args| {
            emit(hwnd, json!({"type":"loading","id":id,"value":false}));
            if let (Some(web), Some(args)) = (web, args) {
                let mut ok = BOOL::default();
                let mut nav = 0;
                args.IsSuccess(&mut ok)?;
                args.NavigationId(&mut nav)?;
                state(hwnd, id, &web);
                if end_gate.borrow_mut().complete(nav, ok.as_bool()) {
                    record_visit(hwnd, id, &web, false);
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_HistoryChanged(
        &HistoryChangedEventHandler::create(Box::new(move |web, _| {
            if let Some(web) = web {
                state(hwnd, id, &web);
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_SourceChanged(
        &SourceChangedEventHandler::create(Box::new(move |web, args| {
            if let (Some(web), Some(args)) = (web, args) {
                state(hwnd, id, &web);
                let mut fresh = BOOL::default();
                args.IsNewDocument(&mut fresh)?;
                if !fresh.as_bool() && gate.borrow().same_document() {
                    record_visit(hwnd, id, &web, true);
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_DocumentTitleChanged(
        &DocumentTitleChangedEventHandler::create(Box::new(move |web, _| {
            if let Some(web) = web {
                state(hwnd, id, &web);
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                args.SetHandled(true)?;
                let mut initiated = BOOL::default();
                args.IsUserInitiated(&mut initiated)?;
                let uri = read_text(|ptr| args.Uri(ptr));
                if !options.get().no_popups() && initiated.as_bool() && policy::site_url(&uri) {
                    emit(hwnd, json!({"type":"popup","id":id,"url":uri}));
                } else {
                    emit(hwnd, json!({"type":"blocked","id":id}));
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_WindowCloseRequested(
        &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
            emit(hwnd, json!({"type":"close","id":id}));
            Ok(())
        })),
        &mut token,
    )?;
    web.cast::<ICoreWebView2_15>()?.add_FaviconChanged(
        &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(web) = sender {
                let location = read_text(|ptr| web.Source(ptr));
                let favicon = web.cast::<ICoreWebView2_15>()?;
                let uri = read_text(|ptr| favicon.FaviconUri(ptr));
                if policy::site_url(&uri) && uri.len() < 4096 {
                    emit(
                        hwnd,
                        json!({"type":"favicon","id":id,"url":location,"src":uri}),
                    );
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    Ok(view)
}
