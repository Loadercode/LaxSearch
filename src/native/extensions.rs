use super::*;

unsafe fn extension_result(hwnd: HWND, status: WinResult<()>) {
    if let Err(e) = status {
        emit(
            hwnd,
            json!({"type":"error","message":format!("WebView2 не принял изменение: {e}")}),
        );
    }
    enqueue(hwnd, Event::RefreshExtensions);
}
impl App {
    unsafe fn profile(&self) -> WinResult<ICoreWebView2Profile7> {
        self.profile_view
            .web
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast()
    }
    pub(super) unsafe fn list_extensions(&self) -> WinResult<()> {
        let hwnd = self.hwnd;
        self.profile()?.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move|status,list|{
            if let (Ok(_),Some(list))=(status,list){
                let mut count=0;list.Count(&mut count)?;
                let items=(0..count).filter_map(|i|list.GetValueAtIndex(i).ok()).collect();
                enqueue(hwnd,Event::Extensions(items));
            }else{
                emit(hwnd,json!({"type":"error","message":"Не удалось получить список расширений."}));
            }
            Ok(())
        })))
    }
    pub(super) unsafe fn show_extensions(&mut self, items: Vec<Extension>) {
        self.extensions.clear();
        let mut result = Vec::new();
        for extension in items {
            let id = read_text(|ptr| extension.Id(ptr));
            let name = read_text(|ptr| extension.Name(ptr));
            let mut enabled = BOOL::default();
            let _ = extension.IsEnabled(&mut enabled);
            result.push(json!({"id":id,"name":name,"enabled":enabled.as_bool()}));
            self.extensions.insert(id, extension);
        }
        self.post(json!({"type":"extensions","items":result}));
    }
    pub(super) unsafe fn add_extension(&self) -> AnyResult<()> {
        let hwnd = self.hwnd;
        let mut buf = vec![0u16; 32768];
        let mut dialog = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd,
            lpstrFilter: w!("Расширение WebView2\0manifest.json\0\0"),
            lpstrTitle: w!("Выберите manifest.json распакованного расширения"),
            lpstrFile: PWSTR(buf.as_mut_ptr()),
            nMaxFile: buf.len() as u32,
            Flags: OFN_DONTADDTORECENT
                | OFN_FILEMUSTEXIST
                | OFN_PATHMUSTEXIST
                | OFN_NOCHANGEDIR
                | OFN_EXPLORER,
            ..Default::default()
        };
        if !GetOpenFileNameW(&mut dialog).as_bool() {
            return Ok(());
        }
        let len = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
        let path = PathBuf::from(String::from_utf16(&buf[..len])?);
        if path.file_name().and_then(|s| s.to_str()) != Some("manifest.json") {
            return Err("Выберите файл manifest.json.".into());
        }
        let dir = path.parent().ok_or("Нет папки расширения")?;
        if fs::metadata(&path)?.len() > 2 * 1024 * 1024 {
            return Err("Слишком большой файл manifest.json".into());
        }
        let prompt=HSTRING::from(format!("Добавить расширение из папки\n{}?\n\nРасширения могут читать и изменять данные сайтов. Устанавливайте только проверенные файлы. Не переносите папку после установки.",dir.display()));
        if MessageBoxW(
            Some(hwnd),
            &prompt,
            w!("Расширения LaxSearch"),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        ) != IDYES
        {
            return Ok(());
        }
        self.profile()?.AddBrowserExtension(
            &HSTRING::from(dir.as_os_str()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |status, _| {
                extension_result(hwnd, status);
                Ok(())
            })),
        )?;
        Ok(())
    }
    pub(super) unsafe fn update_extension(&self, cmd: &Value) -> AnyResult<()> {
        let hwnd = self.hwnd;
        let ext = self
            .extensions
            .get(cmd["extension"].as_str().unwrap_or(""))
            .ok_or("Обновите список расширений.")?;
        if cmd["op"] == "removeExtension" {
            ext.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(
                move |status| {
                    extension_result(hwnd, status);
                    Ok(())
                },
            )))?;
        } else {
            let enable = cmd["enabled"].as_bool().ok_or("Не указан режим.")?;
            ext.Enable(
                enable,
                &BrowserExtensionEnableCompletedHandler::create(Box::new(move |status| {
                    extension_result(hwnd, status);
                    Ok(())
                })),
            )?;
        }
        Ok(())
    }
}

impl App {
    pub(super) unsafe fn find_candidates(&mut self) {
        let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
            self.post(json!({"type":"candidates","items":[]}));
            return;
        };
        let roaming = env::var_os("APPDATA").map(PathBuf::from);
        self.candidates = crate::discover::find(&local, roaming.as_deref());
        let items: Vec<_> = self
            .candidates
            .iter()
            .enumerate()
            .map(|(key, item)| {
                json!({
                    "key":key,"id":item.id,"name":item.name,"profile":item.profile,
                    "browser":item.browser,"version":item.version
                })
            })
            .collect();
        self.post(json!({"type":"candidates","items":items}));
    }
    pub(super) unsafe fn import_candidate(&mut self, cmd: &Value) -> AnyResult<()> {
        let item = cmd["key"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|key| self.candidates.get(key))
            .ok_or("Повторите поиск расширений.")?;
        let hwnd = self.hwnd;
        let profile = self.profile()?;
        let prompt=HSTRING::from(format!("Импортировать «{}» {} из {} ({})?\n\n{}\n\nРазрешения и сайты (кратко): {}\n\nКопируются файлы расширения, без данных профиля и автообновления. Код расширения может получать доступ к страницам и изменять их. Устанавливайте только проверенные расширения.",
            item.name,item.version,item.browser,item.profile,item.path.display(),item.permissions));
        if MessageBoxW(
            Some(hwnd),
            &prompt,
            w!("Импорт расширения в LaxSearch"),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        ) != IDYES
        {
            return Ok(());
        }
        let dest =
            crate::discover::snapshot(item, self.prefs.parent().ok_or("Нет папки профиля.")?)?;
        profile.AddBrowserExtension(
            &HSTRING::from(dest.as_os_str()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |result, _| {
                if result.is_ok() {
                    emit(hwnd, json!({"type":"imported"}));
                }
                extension_result(hwnd, result);
                Ok(())
            })),
        )?;
        Ok(())
    }
}
