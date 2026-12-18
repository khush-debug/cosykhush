use crate::core::state::WindowInstance;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum DragMode {
    Move {
        start_x: f64,
        start_y: f64,
        orig_x: f64,
        orig_y: f64,
    },
    Resize {
        start_x: f64,
        start_y: f64,
        orig_w: f64,
        orig_h: f64,
    },
}

#[component]
pub fn XpWindowFrame(
    win: WindowInstance,
    wm: WindowManager,
    active_drag: RwSignal<Option<(u32, DragMode)>>,
    children: Children,
) -> impl IntoView {
    let uid = win.uid;
    let is_active = move || wm.active_uid.get() == Some(uid);

    let win_style = move || {
        let cur = wm.windows.get().into_iter().find(|w| w.uid == uid);
        let Some(w) = cur else {
            return "display:none;".to_string();
        };
        if w.minimized {
            return "display:none;".to_string();
        }
        if w.maximized {
            format!(
                "left:0px;top:0px;width:100%;height:calc(100% - 30px);z-index:{};",
                w.z
            )
        } else {
            format!(
                "left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px;z-index:{};",
                w.x, w.y, w.w, w.h, w.z
            )
        }
    };

    let win_cls = move || {
        let max = wm
            .windows
            .get()
            .into_iter()
            .find(|w| w.uid == uid)
            .map(|w| w.maximized)
            .unwrap_or(false);
        let mut s = String::from("xp-win");
        if !is_active() {
            s.push_str(" inactive");
        }
        if max {
            s.push_str(" maximized");
        }
        s
    };

    let title_text = move || {
        wm.windows
            .get()
            .into_iter()
            .find(|w| w.uid == uid)
            .map(|w| w.title)
            .unwrap_or_default()
    };

    let icon_str = win.app.icon();

    view! {
        <div
            class=win_cls
            style=win_style
            on:pointerdown=move |_| wm.focus(uid)
        >
            <div
                class="xp-titlebar"
                on:pointerdown=move |e| {
                    if e.button() != 0 { return; }
                    if let Some(w) = wm.windows.get_untracked().into_iter().find(|x| x.uid == uid) {
                        if !w.maximized {
                            wm.focus(uid);
                            active_drag.set(Some((
                                uid,
                                DragMode::Move {
                                    start_x: e.client_x() as f64,
                                    start_y: e.client_y() as f64,
                                    orig_x: w.x,
                                    orig_y: w.y,
                                },
                            )));
                        }
                    }
                }
                on:dblclick=move |_| wm.toggle_maximize(uid)
            >
                <span class="xp-title-icon">{icon_str}</span>
                <span class="xp-title-text">{title_text}</span>
                <div class="xp-caps" on:pointerdown=move |e| e.stop_propagation()>
                    <button class="xp-cap" type="button" title="Minimize" aria-label="Minimize" on:click=move |_| wm.toggle_minimize(uid)>"_"</button>
                    <button class="xp-cap" type="button" title="Maximize / Restore" aria-label="Maximize" on:click=move |_| wm.toggle_maximize(uid)>"□"</button>
                    <button class="xp-cap close" type="button" title="Close" aria-label="Close" on:click=move |_| wm.close(uid)>"×"</button>
                </div>
            </div>
            <div class="xp-body">
                {children()}
            </div>
            <div
                class="xp-resize-handle"
                on:pointerdown=move |e| {
                    e.stop_propagation();
                    if let Some(w) = wm.windows.get_untracked().into_iter().find(|x| x.uid == uid) {
                        if !w.maximized {
                            wm.focus(uid);
                            active_drag.set(Some((
                                uid,
                                DragMode::Resize {
                                    start_x: e.client_x() as f64,
                                    start_y: e.client_y() as f64,
                                    orig_w: w.w,
                                    orig_h: w.h,
                                },
                            )));
                        }
                    }
                }
            ></div>
        </div>
    }
}
