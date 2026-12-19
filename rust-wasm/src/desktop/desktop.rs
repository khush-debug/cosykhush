use crate::applications::render_app;
use crate::core::configuration::SiteData;
use crate::core::state::{AppId, ScreenMode, TimeOfDay};
use crate::core::storage::{get_str, set_str, KEY_SEEN, KEY_TOD, KEY_WELCOME};
use crate::room::environment::gloo_timeout;
use crate::services::audio::{self, play, UiSound};
use crate::windows::manager::WindowManager;
use crate::windows::window::{DragMode, XpWindowFrame};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

struct DesktopIconDef {
    app: AppId,
    label: &'static str,
    left: &'static str,
    top: &'static str,
}

const DESKTOP_ICONS: &[DesktopIconDef] = &[
    DesktopIconDef {
        app: AppId::Resume,
        label: "My Resume",
        left: "66%",
        top: "6%",
    },
    DesktopIconDef {
        app: AppId::Games,
        label: "Games",
        left: "84%",
        top: "8%",
    },
    DesktopIconDef {
        app: AppId::Contact,
        label: "Contact Me",
        left: "84%",
        top: "28%",
    },
    DesktopIconDef {
        app: AppId::Music,
        label: "My Music",
        left: "22%",
        top: "16%",
    },
    DesktopIconDef {
        app: AppId::Projects,
        label: "My Projects",
        left: "10%",
        top: "46%",
    },
    DesktopIconDef {
        app: AppId::Recycle,
        label: "Recycle Bin",
        left: "4%",
        top: "68%",
    },
    DesktopIconDef {
        app: AppId::About,
        label: "About Me",
        left: "73%",
        top: "62%",
    },
];

#[component]
pub fn DesktopView(
    site: RwSignal<SiteData>,
    skip_boot: bool,
    initial_open: Option<(AppId, Option<String>)>,
    #[prop(optional)] on_back_to_room: Option<Callback<()>>,
) -> impl IntoView {
    let initial_mode = if skip_boot {
        ScreenMode::Desktop
    } else if get_str(KEY_SEEN).is_some() {
        ScreenMode::Login
    } else {
        ScreenMode::Boot
    };

    let mode = RwSignal::new(initial_mode);
    let tod = RwSignal::new(TimeOfDay::from_str_name(
        &get_str(KEY_TOD).unwrap_or_else(|| "day".into()),
    ));
    let wm = WindowManager::new();
    let start_open = RwSignal::new(false);
    let tray_vol_open = RwSignal::new(false);
    let ctx_menu = RwSignal::new(Option::<(f64, f64)>::None);
    let selected_icon = RwSignal::new(Option::<AppId>::None);
    let active_drag = RwSignal::new(Option::<(u32, DragMode)>::None);
    let clock_str = RwSignal::new(format_clock());
    let vol_prefs = RwSignal::new(audio::get_prefs());

    // Update clock periodically (cleaned up on unmount)
    Effect::new(move |_| {
        let cb = wasm_bindgen::closure::Closure::<dyn Fn()>::new(move || {
            clock_str.set(format_clock());
        });
        let id = web_sys::window().and_then(|win| {
            win.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                15000,
            )
            .ok()
        });
        cb.forget();
        on_cleanup(move || {
            if let (Some(win), Some(iid)) = (web_sys::window(), id) {
                win.clear_interval_with_handle(iid);
            }
        });
    });

    // Boot auto-advance
    if initial_mode == ScreenMode::Boot {
        gloo_timeout(2100, move || {
            if mode.get_untracked() == ScreenMode::Boot {
                set_str(KEY_SEEN, "1");
                mode.set(ScreenMode::Login);
            }
        });
    }

    // Open initial windows on desktop entry
    Effect::new(move |_| {
        if mode.get() == ScreenMode::Desktop && wm.windows.get_untracked().is_empty() {
            if let Some((app, arg)) = initial_open.clone() {
                wm.open(app, arg);
            } else if get_str(KEY_WELCOME).as_deref() != Some("0") {
                wm.open(AppId::Welcome, None);
            }
        }
    });

    let set_tod = move |next: TimeOfDay| {
        tod.set(next);
        set_str(KEY_TOD, next.as_str());
        play(UiSound::Click);
    };

    let enter_desktop_from_login = move || {
        set_str(KEY_SEEN, "1");
        mode.set(ScreenMode::Desktop);
        play(UiSound::Startup);
        wm.show_balloon(
            "Welcome to Khush XP",
            "Double-click My Resume or My Projects to explore.",
        );
    };

    let on_pointer_move = move |e: web_sys::PointerEvent| {
        if let Some((uid, drag)) = active_drag.get_untracked() {
            let cx = e.client_x() as f64;
            let cy = e.client_y() as f64;
            match drag {
                DragMode::Move {
                    start_x,
                    start_y,
                    orig_x,
                    orig_y,
                } => {
                    wm.move_to(uid, orig_x + (cx - start_x), orig_y + (cy - start_y));
                }
                DragMode::Resize {
                    start_x,
                    start_y,
                    orig_w,
                    orig_h,
                } => {
                    wm.resize_to(uid, orig_w + (cx - start_x), orig_h + (cy - start_y));
                }
            }
        }
    };

    let on_pointer_up = move |_| {
        if active_drag.get_untracked().is_some() {
            active_drag.set(None);
        }
    };

    let on_keydown = move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            start_open.set(false);
            tray_vol_open.set(false);
            ctx_menu.set(None);
        }
    };

    let _ = on_back_to_room;

    view! {
        <div
            class="xp-desktop"
            tabindex="0"
            on:pointermove=on_pointer_move
            on:pointerup=on_pointer_up
            on:keydown=on_keydown
        >
            // Boot Screen
            {move || (mode.get() == ScreenMode::Boot).then(|| view! {
                <div class="xp-screen xp-boot" on:click=move |_| { set_str(KEY_SEEN, "1"); mode.set(ScreenMode::Login); }>
                    <div class="boot-center">
                        <div class="boot-owner">"Khushman Singh Gill®"</div>
                        <div class="wordmark"><span class="wm-name">"Khush"</span><span class="wm-xp">"xp"</span></div>
                        <div class="boot-bar"><div class="boot-track"><i></i><i></i><i></i></div></div>
                    </div>
                    <div class="boot-copy">"Copyright © 2026 Khushman Singh Gill"</div>
                    <div class="boot-skip">"Click anywhere to skip"</div>
                    <div class="boot-foot">"Rust + WASM Edition"</div>
                </div>
            })}

            // Login Screen
            {move || (mode.get() == ScreenMode::Login).then(|| view! {
                <div class="xp-screen xp-login">
                    <div class="login-bar-top"></div>
                    <div class="login-mid">
                        <div class="login-left">
                            <div class="wordmark" style="justify-content:flex-end;">
                                <span class="wm-name">"Khush"</span><span class="wm-xp">"xp"</span>
                            </div>
                            <p style="margin:6px 0 0;font-size:12px;opacity:.9;">"Frontend · UI/UX · Brand Strategy"</p>
                            <p style="margin:12px 0 0;font-size:11.5px;opacity:.78;">"To begin, click Khushman Gill to log in"</p>
                        </div>
                        <div class="login-divider"></div>
                        <div>
                            <button class="user-tile" type="button" on:click=move |_| enter_desktop_from_login()>
                                <span class="user-avatar">"👨‍💻"</span>
                                <span>
                                    <span class="user-name">"Khushman Gill"</span>
                                    <span class="user-role">"Frontend · UI/UX · Brand Strategy"</span>
                                </span>
                            </button>
                            <div class="tod-row">
                                <button class=move || if tod.get() == TimeOfDay::Day { "tod-btn active" } else { "tod-btn" } type="button" on:click=move |_| set_tod(TimeOfDay::Day)>"☀️ Day"</button>
                                <button class=move || if tod.get() == TimeOfDay::Sunset { "tod-btn active" } else { "tod-btn" } type="button" on:click=move |_| set_tod(TimeOfDay::Sunset)>"🌇 Sunset"</button>
                                <button class=move || if tod.get() == TimeOfDay::Night { "tod-btn active" } else { "tod-btn" } type="button" on:click=move |_| set_tod(TimeOfDay::Night)>"🌙 Night"</button>
                            </div>
                        </div>
                    </div>
                    <div class="login-bar-bot">
                        <button class="login-off-btn" type="button" on:click=move |_| { play(UiSound::Shutdown); mode.set(ScreenMode::Off); }>
                            <span class="off-badge">"⏻"</span>
                            <span>"Turn off Khush XP"</span>
                        </button>
                        <span style="font-size:11.5px;opacity:.85;">"After you log on, my résumé is one double-click away."</span>
                    </div>
                </div>
            })}

            // Shutdown Screen
            {move || (mode.get() == ScreenMode::Off).then(|| view! {
                <div class="xp-screen xp-off">
                    <div class="wordmark"><span class="wm-name">"Khush"</span><span class="wm-xp">"xp"</span></div>
                    <p style="font-size:14px;">"It’s now safe to close this tab."</p>
                    <button class="xp-btn default" type="button" on:click=move |_| { mode.set(ScreenMode::Boot); gloo_timeout(1200, move || mode.set(ScreenMode::Login)); }>"Restart Khush XP"</button>
                </div>
            })}

            // Wallpaper
            <div class=move || tod.get().css_class()>
                <div class="wp-stars"></div>
                <div class="wp-cloud c1"></div>
                <div class="wp-cloud c2"></div>
                <div class="wp-cloud c3"></div>
                <div class="wp-hill"></div>
                <div class="wp-grain"></div>
            </div>

            // Desktop Icons + Windows Area
            <div
                class="desktop-area"
                on:click=move |_| {
                    selected_icon.set(None);
                    start_open.set(false);
                    tray_vol_open.set(false);
                    ctx_menu.set(None);
                }
                on:contextmenu=move |e| {
                    e.prevent_default();
                    ctx_menu.set(Some((e.client_x() as f64, e.client_y() as f64)));
                }
            >
                {DESKTOP_ICONS.iter().map(|ico| {
                    let app = ico.app;
                    let style = format!("left:{};top:{};", ico.left, ico.top);
                    view! {
                        <button
                            class=move || if selected_icon.get() == Some(app) { "desk-icon selected" } else { "desk-icon" }
                            type="button"
                            style=style
                            on:click=move |e| {
                                e.stop_propagation();
                                selected_icon.set(Some(app));
                                play(UiSound::Click);
                            }
                            on:dblclick=move |e| {
                                e.stop_propagation();
                                wm.open(app, None);
                            }
                        >
                            <span class="desk-ico-art" style="font-size:40px;">{app.icon()}</span>
                            <span class="desk-label">{ico.label}</span>
                        </button>
                    }
                }).collect_view()}

                // Managed Windows
                <For
                    each=move || wm.windows.get()
                    key=|w| w.uid
                    children=move |win| {
                        let win_clone = win.clone();
                        view! {
                            <XpWindowFrame win=win.clone() wm=wm active_drag=active_drag>
                                {render_app(win_clone, wm, site, tod)}
                            </XpWindowFrame>
                        }
                    }
                />
            </div>

            // Desktop Context Menu
            {move || ctx_menu.get().map(|(x, y)| view! {
                <div class="ctx-menu" style=format!("left:{x:.0}px;top:{y:.0}px;") on:click=move |e| e.stop_propagation()>
                    <button type="button" on:click=move |_| { ctx_menu.set(None); wm.open(AppId::Projects, None); }>"Open My Projects"</button>
                    <button type="button" on:click=move |_| { ctx_menu.set(None); wm.open(AppId::Resume, None); }>"Open My Resume"</button>
                    <button type="button" on:click=move |_| { ctx_menu.set(None); wm.open(AppId::Notepad, None); }>"New Text Document"</button>
                    <div class="ctx-sep"></div>
                    <button type="button" on:click=move |_| { ctx_menu.set(None); set_tod(tod.get().cycle()); }>"Cycle Time of Day"</button>
                    <button type="button" on:click=move |_| { ctx_menu.set(None); wm.open(AppId::Settings, None); }>"Properties"</button>
                </div>
            })}

            // Start Menu
            {move || start_open.get().then(|| view! {
                <div class="start-menu" on:click=move |e| e.stop_propagation()>
                    <div class="sm-head">
                        <span class="sm-pic">"👨‍💻"</span>
                        <span>"Khushman Gill"</span>
                    </div>
                    <div class="sm-cols">
                        <div class="sm-left">
                            {[
                                (AppId::Browser, "Khush Explorer", "Browse projects"),
                                (AppId::Contact, "Contact Me", "Send an email"),
                                (AppId::Projects, "My Projects", "Selected works"),
                                (AppId::Resume, "My Resume", "Interactive CV"),
                                (AppId::Music, "My Music", "Playlist player"),
                                (AppId::Paint, "Paint", "Draw on canvas"),
                                (AppId::Notepad, "Notepad", "Plain text notes"),
                                (AppId::Guestbook, "Guestbook", "Leave a note"),
                            ].into_iter().map(|(app, label, sub)| view! {
                                <button class="sm-item" type="button" on:click=move |_| { start_open.set(false); wm.open(app, None); }>
                                    <span style="font-size:20px;">{app.icon()}</span>
                                    <span><strong>{label}</strong><small>{sub}</small></span>
                                </button>
                            }).collect_view()}
                        </div>
                        <div class="sm-right">
                            {[
                                (AppId::About, "About Me"),
                                (AppId::Games, "Games"),
                                (AppId::Mines, "Mines"),
                                (AppId::Solitaire, "Solitaire"),
                                (AppId::Snake, "Grass Snake"),
                                (AppId::Reversi, "Reversi"),
                                (AppId::Typer, "Headline Rush"),
                                (AppId::Inbox, "Inbox Zero"),
                                (AppId::Pinball, "Pinball"),
                                (AppId::Settings, "Display"),
                                (AppId::Run, "Run…"),
                            ].into_iter().map(|(app, label)| view! {
                                <button class="sm-item" type="button" on:click=move |_| { start_open.set(false); wm.open(app, None); }>
                                    <span>{app.icon()}</span>
                                    <span>{label}</span>
                                </button>
                            }).collect_view()}
                        </div>
                    </div>
                    <div class="sm-foot">
                        <button type="button" on:click=move |_| { start_open.set(false); wm.close_all(); mode.set(ScreenMode::Login); }>"🔑 Log Off"</button>
                        <button type="button" on:click=move |_| { start_open.set(false); wm.close_all(); play(UiSound::Shutdown); mode.set(ScreenMode::Off); }>"⏻ Turn Off"</button>
                    </div>
                </div>
            })}

            // Volume Popup
            {move || tray_vol_open.get().then(|| view! {
                <div class="tray-popup" on:click=move |e| e.stop_propagation()>
                    <strong style="font-size:11.5px;">"Volume"</strong>
                    <input
                        type="range"
                        min="0"
                        max="100"
                        prop:value=move || (vol_prefs.get().v * 100.0).round().to_string()
                        on:input=move |e| {
                            if let Ok(pct) = event_target_value(&e).parse::<f64>() {
                                audio::set_volume(pct / 100.0);
                                vol_prefs.set(audio::get_prefs());
                            }
                        }
                    />
                    <label style="display:flex;align-items:center;gap:6px;font-size:11px;cursor:pointer;">
                        <input
                            type="checkbox"
                            prop:checked=move || vol_prefs.get().m
                            on:change=move |_| {
                                let next = !vol_prefs.get().m;
                                audio::set_muted(next);
                                vol_prefs.set(audio::get_prefs());
                            }
                        />
                        "Mute"
                    </label>
                </div>
            })}

            // Balloon Tip
            {move || wm.balloon.get().map(|b| view! {
                <div class="xp-balloon" on:click=move |_| wm.balloon.set(None)>
                    <div class="balloon-head">
                        <span>"ℹ️ " {b.title}</span>
                        <button class="balloon-close" type="button" on:click=move |e| { e.stop_propagation(); wm.balloon.set(None); }>"×"</button>
                    </div>
                    <div style="font-size:11px;color:#222;">{b.body}</div>
                </div>
            })}

            // Taskbar
            <div class="xp-taskbar" role="toolbar" aria-label="Taskbar">
                <button
                    class=move || if start_open.get() { "start-btn open" } else { "start-btn" }
                    type="button"
                    on:click=move |e| {
                        e.stop_propagation();
                        play(UiSound::Click);
                        tray_vol_open.set(false);
                        start_open.update(|o| *o = !*o);
                    }
                >
                    <span>"⊞"</span>
                    <span>"start"</span>
                </button>
                <div class="tb-tasks">
                    <For
                        each=move || wm.windows.get()
                        key=|w| w.uid
                        children=move |w| {
                            let uid = w.uid;
                            let icon = w.app.icon();
                            let title = w.title.clone();
                            view! {
                                <button
                                    class=move || {
                                        let active = wm.active_uid.get() == Some(uid);
                                        let min = wm.windows.get().into_iter().find(|x| x.uid == uid).map(|x| x.minimized).unwrap_or(false);
                                        if active && !min { "tb-task active" } else { "tb-task" }
                                    }
                                    type="button"
                                    on:click=move |_| {
                                        if wm.active_uid.get() == Some(uid) {
                                            wm.toggle_minimize(uid);
                                        } else {
                                            wm.focus(uid);
                                            play(UiSound::Click);
                                        }
                                    }
                                >
                                    <span>{icon}</span>
                                    <span>{title}</span>
                                </button>
                            }
                        }
                    />
                </div>
                <div class="tb-tray">
                    <button class="tray-btn" type="button" title="Toggle time of day" on:click=move |_| set_tod(tod.get().cycle())>{move || tod.get().icon()}</button>
                    <button class="tray-btn" type="button" title="Khush Net connected" on:click=move |_| wm.show_balloon("Khush Net", "Connected at 56 kbps of pure nostalgia.")>"🖧"</button>
                    <button class="tray-btn" type="button" title="Volume" on:click=move |e| { e.stop_propagation(); start_open.set(false); tray_vol_open.update(|o| *o = !*o); }>
                        {move || if vol_prefs.get().m { "🔇" } else { "🔊" }}
                    </button>
                    <span class="tray-clock">{clock_str}</span>
                </div>
            </div>
        </div>
    }
}

fn format_clock() -> String {
    let d = js_sys::Date::new_0();
    let h = d.get_hours();
    let m = d.get_minutes();
    let ampm = if h >= 12 { "PM" } else { "AM" };
    let h12 = match h % 12 {
        0 => 12,
        x => x,
    };
    format!("{h12}:{m:02} {ampm}")
}
