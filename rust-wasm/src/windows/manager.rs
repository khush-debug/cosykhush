use crate::core::state::{AppId, BalloonTip, WindowInstance};
use crate::services::audio::{play, UiSound};
use crate::utils::geometry::{clamp_window_rect, viewport_size};
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct WindowManager {
    pub windows: RwSignal<Vec<WindowInstance>>,
    pub active_uid: RwSignal<Option<u32>>,
    pub balloon: RwSignal<Option<BalloonTip>>,
    next_uid: RwSignal<u32>,
    next_z: RwSignal<u32>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: RwSignal::new(Vec::new()),
            active_uid: RwSignal::new(None),
            balloon: RwSignal::new(None),
            next_uid: RwSignal::new(1),
            next_z: RwSignal::new(10),
        }
    }

    pub fn open(&self, app: AppId, arg: Option<String>) {
        // Focus existing window for singleton apps
        let existing = self
            .windows
            .get_untracked()
            .into_iter()
            .find(|w| w.app == app);

        if let Some(w) = existing {
            let uid = w.uid;
            if let Some(new_arg) = arg {
                self.windows.update(|list| {
                    if let Some(win) = list.iter_mut().find(|x| x.uid == uid) {
                        win.arg = Some(new_arg);
                        win.minimized = false;
                    }
                });
            } else {
                self.windows.update(|list| {
                    if let Some(win) = list.iter_mut().find(|x| x.uid == uid) {
                        win.minimized = false;
                    }
                });
            }
            self.focus(uid);
            play(UiSound::Restore);
            return;
        }

        let uid = self.next_uid.get_untracked();
        self.next_uid.set(uid + 1);
        let z = self.next_z.get_untracked();
        self.next_z.set(z + 1);

        let (vw, vh) = viewport_size();
        let (dw, dh) = app.default_size();
        let count = self.windows.get_untracked().len() as f64;
        let offset = (count % 6.0) * 24.0;
        let cx = ((vw - dw) * 0.5 + offset).max(12.0);
        let cy = ((vh - 30.0 - dh) * 0.42 + offset).max(12.0);
        let (x, y, w, h) = clamp_window_rect(cx, cy, dw, dh, vw, vh);

        let inst = WindowInstance {
            uid,
            app,
            title: app.title().to_string(),
            arg,
            x,
            y,
            w,
            h,
            z,
            minimized: false,
            maximized: false,
        };
        self.windows.update(|list| list.push(inst));
        self.active_uid.set(Some(uid));
        play(UiSound::Open);
    }

    pub fn focus(&self, uid: u32) {
        let z = self.next_z.get_untracked();
        self.next_z.set(z + 1);
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|x| x.uid == uid) {
                w.z = z;
                w.minimized = false;
            }
        });
        self.active_uid.set(Some(uid));
    }

    pub fn close(&self, uid: u32) {
        play(UiSound::Close);
        self.windows.update(|list| list.retain(|x| x.uid != uid));
        if self.active_uid.get_untracked() == Some(uid) {
            let top = self
                .windows
                .get_untracked()
                .into_iter()
                .filter(|w| !w.minimized)
                .max_by_key(|w| w.z)
                .map(|w| w.uid);
            self.active_uid.set(top);
        }
    }

    pub fn close_all(&self) {
        self.windows.set(Vec::new());
        self.active_uid.set(None);
    }

    pub fn toggle_minimize(&self, uid: u32) {
        let mut now_min = false;
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|x| x.uid == uid) {
                w.minimized = !w.minimized;
                now_min = w.minimized;
            }
        });
        if now_min {
            play(UiSound::Minimize);
            if self.active_uid.get_untracked() == Some(uid) {
                let top = self
                    .windows
                    .get_untracked()
                    .into_iter()
                    .filter(|w| !w.minimized)
                    .max_by_key(|w| w.z)
                    .map(|w| w.uid);
                self.active_uid.set(top);
            }
        } else {
            self.focus(uid);
            play(UiSound::Restore);
        }
    }

    pub fn toggle_maximize(&self, uid: u32) {
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|x| x.uid == uid) {
                w.maximized = !w.maximized;
                w.minimized = false;
            }
        });
        self.focus(uid);
        play(UiSound::Click);
    }

    pub fn move_to(&self, uid: u32, x: f64, y: f64) {
        let (vw, vh) = viewport_size();
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|w| w.uid == uid) {
                let (cx, cy, _, _) = clamp_window_rect(x, y, w.w, w.h, vw, vh);
                w.x = cx;
                w.y = cy;
            }
        });
    }

    pub fn resize_to(&self, uid: u32, nw: f64, nh: f64) {
        let (vw, vh) = viewport_size();
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|w| w.uid == uid) {
                w.w = nw.clamp(260.0, vw - 12.0);
                w.h = nh.clamp(160.0, vh - 42.0);
            }
        });
    }

    pub fn set_title(&self, uid: u32, title: String) {
        self.windows.update(|list| {
            if let Some(w) = list.iter_mut().find(|w| w.uid == uid) {
                w.title = title;
            }
        });
    }

    pub fn show_balloon(&self, title: impl Into<String>, body: impl Into<String>) {
        play(UiSound::Balloon);
        self.balloon.set(Some(BalloonTip {
            title: title.into(),
            body: body.into(),
        }));
    }
}
