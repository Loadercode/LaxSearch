//! Cooperative suspension only. Never evict or navigate an idle page:
//! Chromium owns the document, including any unsaved forms.
use super::*;

impl App {
    pub(super) unsafe fn sleep(&mut self, id: u32) {
        let hwnd = self.hwnd;
        let allowed = self.economy && self.selected != id && self.transfers.is_empty();
        if allowed {
            if let Some(page) = self.pages.get(&id) {
                let mut playing = BOOL::from(true);
                if let (Ok(audio), Ok(engine)) = (
                    page.web.cast::<ICoreWebView2_8>(),
                    page.web.cast::<ICoreWebView2_3>(),
                ) {
                    if audio.IsDocumentPlayingAudio(&mut playing).is_ok() && !playing.as_bool() {
                        let completed =
                            TrySuspendCompletedHandler::create(Box::new(move |status, ok| {
                                enqueue(hwnd, Event::Suspended(id, status.is_ok() && ok));
                                Ok(())
                            }));
                        if engine.TrySuspend(&completed).is_ok() {
                            self.sleep_requests.insert(id);
                            return;
                        }
                    }
                }
            }
        }
        self.post(json!({"type":"sleep","id":id,"value":false}));
    }
    pub(super) unsafe fn suspended(&mut self, id: u32, ok: bool) {
        // Selection or economy mode may have changed while TrySuspend was pending.
        if self.selected == id
            || !self.economy
            || !ok
            || !self.sleep_requests.contains(&id)
            || !self.transfers.is_empty()
        {
            self.wake(id);
            return;
        }
        if let Some(page) = self.pages.get(&id) {
            if let Ok(engine) = page.web.cast::<ICoreWebView2_19>() {
                let _ =
                    engine.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
            }
            self.post(json!({"type":"sleep","id":id,"value":true}));
        }
    }
    pub(super) unsafe fn wake(&mut self, id: u32) {
        self.sleep_requests.remove(&id);
        if let Some(page) = self.pages.get(&id) {
            if let Ok(engine) = page.web.cast::<ICoreWebView2_19>() {
                let _ =
                    engine.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
            }
            if let Ok(engine) = page.web.cast::<ICoreWebView2_3>() {
                let _ = engine.Resume();
            }
            self.post(json!({"type":"sleep","id":id,"value":false}));
        }
    }
}
