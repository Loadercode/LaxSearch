use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy)]
pub(super) struct SiteOptions {
    scripts: bool,
    no_popups: bool,
    quiet: bool,
    media: bool,
    location: bool,
    zoom: u64,
}
impl Default for SiteOptions {
    fn default() -> Self {
        Self {
            scripts: true,
            no_popups: false,
            quiet: false,
            media: false,
            location: false,
            zoom: 100,
        }
    }
}
pub(super) type Options = Rc<Cell<SiteOptions>>;
impl SiteOptions {
    pub(super) fn no_popups(self) -> bool {
        self.no_popups
    }
    pub(super) unsafe fn apply(self, page: &View, zoom: bool) -> WinResult<()> {
        page.web.Settings()?.SetIsScriptEnabled(self.scripts)?;
        if zoom {
            page.controller.SetZoomFactor(self.zoom as f64 / 100.)?;
        }
        Ok(())
    }
}

pub(super) unsafe fn setup(view: &View, options: Options, hwnd: HWND, id: u32) -> WinResult<()> {
    let mut token = 0;
    options.get().apply(view, true)?;
    view.web.add_PermissionRequested(
        &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                args.PermissionKind(&mut kind)?;
                let settings = options.get();
                let deny = match kind {
                    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => settings.quiet,
                    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => settings.location,
                    COREWEBVIEW2_PERMISSION_KIND_CAMERA
                    | COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => settings.media,
                    _ => false,
                };
                if deny {
                    if let Ok(v3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                        v3.SetSavesInProfile(false)?;
                    }
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    view.controller.add_ZoomFactorChanged(
        &ZoomFactorChangedEventHandler::create(Box::new(move |controller, _| {
            if let Some(controller) = controller {
                let mut factor = 1.;
                controller.ZoomFactor(&mut factor)?;
                emit(
                    hwnd,
                    json!({"type":"zoom","id":id,"percent":(factor*100.).round() as u32}),
                );
            }
            Ok(())
        })),
        &mut token,
    )?;
    if let Ok(api) = view.web.cast::<ICoreWebView2_28>() {
        if let Ok(find) = api.Find() {
            find.add_ActiveMatchIndexChanged(
                &FindActiveMatchIndexChangedEventHandler::create(Box::new(move |s, _| {
                    if let Some(s) = s {
                        find_info(hwnd, id, &s);
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            find.add_MatchCountChanged(
                &FindMatchCountChangedEventHandler::create(Box::new(move |s, _| {
                    if let Some(s) = s {
                        find_info(hwnd, id, &s);
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
    }
    view.web.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
        &DownloadStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let operation = args.DownloadOperation()?;
                // Leave WebView2's own file choice, warnings, and download UI in control.
                let key = NEXT.with(|counter| {
                    let v = counter.get() + 1;
                    counter.set(v);
                    v
                });
                let mut token = 0;
                operation.add_StateChanged(
                    &StateChangedEventHandler::create(Box::new(move |_, _| {
                        enqueue(hwnd, Event::TransferChanged(key));
                        Ok(())
                    })),
                    &mut token,
                )?;
                enqueue(hwnd, Event::TransferStarted(key, operation));
            }
            Ok(())
        })),
        &mut token,
    )?;
    Ok(())
}
thread_local! {static NEXT:Cell<u64>=Cell::new(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64*100);}
unsafe fn find_info(hwnd: HWND, id: u32, find: &ICoreWebView2Find) {
    let mut active = -1;
    let mut total = 0;
    let _ = find.ActiveMatchIndex(&mut active);
    let _ = find.MatchCount(&mut total);
    emit(
        hwnd,
        json!({"type":"matches","id":id,"index":active+1,"total":total}),
    );
}

impl App {
    pub(super) unsafe fn transfer_changed(&mut self, key: u64) {
        let Some(op) = self.transfers.get(&key) else {
            return;
        };
        let name = read_text(|s| op.ResultFilePath(s));
        let name = Path::new(&name)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let uri = read_text(|s| op.Uri(s));
        let host = uri
            .strip_prefix("https://")
            .and_then(|u| u.split('/').next())
            .unwrap_or("")
            .rsplit('@')
            .next()
            .unwrap_or("");
        let mut done = 0;
        let mut total = -1;
        let mut state = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
        let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NONE;
        let mut resume = BOOL::default();
        let _ = op.BytesReceived(&mut done);
        let _ = op.TotalBytesToReceive(&mut total);
        let _ = op.CanResume(&mut resume);
        let _ = op.InterruptReason(&mut reason);
        let status = if op.State(&mut state).is_err() {
            "failed"
        } else {
            match state {
                COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => "complete",
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED
                    if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED =>
                {
                    "cancelled"
                }
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED if resume.as_bool() => "paused",
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED => "failed",
                _ => "running",
            }
        };
        self.post(json!({"type":"transfer","key":key.to_string(),"name":name,"host":host,"done":done,"total":total,"status":status}));
        if !matches!(status, "running" | "paused") {
            self.transfers.remove(&key);
        }
    }
    pub(super) unsafe fn tools_command(&mut self, op: &str, id: u32, cmd: &Value) -> AnyResult<()> {
        let hwnd = self.hwnd;
        match op {
            "preferences" => {
                self.economy = cmd["economy"] == true;
                if !self.economy {
                    for key in self.sleep_requests.clone() {
                        self.wake(key);
                    }
                }
                let old = self.options.get();
                let new = SiteOptions {
                    scripts: cmd["scripts"] != false,
                    no_popups: cmd["noPopups"] == true,
                    quiet: cmd["quiet"] == true,
                    location: cmd["location"] == true,
                    media: cmd["media"] == true,
                    zoom: cmd["zoom"].as_u64().unwrap_or(100).clamp(50, 250),
                };
                self.options.set(new);
                for page in self.pages.values() {
                    new.apply(page, new.zoom != old.zoom)?;
                }
                let tracking = match cmd["tracking"].as_str() {
                    Some("basic") => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
                    Some("strict") => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
                    _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED,
                };
                self.profile_view
                    .web
                    .cast::<ICoreWebView2_13>()?
                    .Profile()?
                    .cast::<ICoreWebView2Profile3>()?
                    .SetPreferredTrackingPreventionLevel(tracking)?;
            }
            "clearProfile" => {
                let kind = cmd["kind"]
                    .as_str()
                    .ok_or("Не выбран вид данных.")?
                    .to_owned();
                let mask = match kind.as_str() {
                    "cache" => COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE,
                    "site" => COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE,
                    "history" => COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY,
                    "downloads" => COREWEBVIEW2_BROWSING_DATA_KINDS_DOWNLOAD_HISTORY,
                    _ => return Err("Неизвестный вид данных".into()),
                };
                let cb = ClearBrowsingDataCompletedHandler::create(Box::new(move |res| {
                    emit(
                        hwnd,
                        json!({"type":"clearResult","kind":kind,"ok":res.is_ok()}),
                    );
                    Ok(())
                }));
                self.profile_view
                    .web
                    .cast::<ICoreWebView2_13>()?
                    .Profile()?
                    .cast::<ICoreWebView2Profile2>()?
                    .ClearBrowsingData(mask, &cb)?;
            }
            "transferStatus" => {
                for key in self.transfers.keys().copied().collect::<Vec<_>>() {
                    self.transfer_changed(key);
                }
            }
            "transferAction" => {
                let key = cmd["key"].as_str().unwrap_or("").parse::<u64>()?;
                if let Some(transfer) = self.transfers.get(&key) {
                    match cmd["action"].as_str() {
                        Some("pause") => transfer.Pause()?,
                        Some("resume") => transfer.Resume()?,
                        Some("cancel") => transfer.Cancel()?,
                        _ => {}
                    }
                    self.transfer_changed(key);
                }
            }
            "focusFind" => {
                self.shell
                    .controller
                    .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
                self.post(json!({"type":"focusFind","id":id}));
            }
            "zoom" | "mute" | "find" | "showDownloads" => {
                let Some(page) = self.pages.get(&id) else {
                    return Ok(());
                };
                match op {
                    "zoom" => page.controller.SetZoomFactor(
                        (cmd["percent"].as_u64().unwrap_or(100).clamp(50, 250) as f64) / 100.,
                    )?,
                    "mute" => {
                        let v = page.web.cast::<ICoreWebView2_8>()?;
                        v.SetIsMuted(cmd["value"] == true)?;
                        let mut value = BOOL::default();
                        v.IsMuted(&mut value)?;
                        self.post(json!({"type":"muted","id":id,"value":value.as_bool()}));
                    }
                    "showDownloads" => {
                        page.web
                            .cast::<ICoreWebView2_9>()?
                            .OpenDefaultDownloadDialog()?;
                    }
                    _ => {
                        let api = page
                            .web
                            .cast::<ICoreWebView2_28>()
                            .map_err(|_| "Для поиска обновите Microsoft Edge WebView2 Runtime.")?;
                        let find = api.Find()?;
                        match cmd["action"].as_str() {
                            Some("stop") => find.Stop()?,
                            Some("next") => find.FindNext()?,
                            Some("prev") => find.FindPrevious()?,
                            Some("start") => {
                                let term = cmd["text"].as_str().unwrap_or("");
                                if term.is_empty() || term.len() > 2048 {
                                    return Ok(());
                                }
                                let options = self
                                    .sites
                                    .cast::<ICoreWebView2Environment15>()?
                                    .CreateFindOptions()?;
                                options.SetFindTerm(&HSTRING::from(term))?;
                                options.SetSuppressDefaultFindDialog(true)?;
                                options.SetShouldHighlightAllMatches(true)?;
                                options.SetIsCaseSensitive(cmd["sensitive"] == true)?;
                                let callback_find = find.clone();
                                find.Start(
                                    &options,
                                    &FindStartCompletedHandler::create(Box::new(move |res| {
                                        if res.is_ok() {
                                            find_info(hwnd, id, &callback_find);
                                        }
                                        Ok(())
                                    })),
                                )?;
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}
