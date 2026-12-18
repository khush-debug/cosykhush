use crate::components::dialog::ConfirmPortfolioDialog;
use crate::core::configuration::{LinkResponse, RoomMeta, SiteData, CV_PDF_URL, TOTAL_SECRETS};
use crate::core::geometry::{project_box, project_screen};
use crate::core::state::AppId;
use crate::core::storage::{get_eggs, record_egg};
use crate::desktop::desktop::DesktopView;
use crate::services::assets::fetch_json;
use crate::services::audio::{play, UiSound};
use crate::services::browser::{set_document_title, trigger_download};
use crate::services::fullscreen::toggle_fullscreen;
use crate::services::radio;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone)]
struct ArtItem {
    hot: &'static str,
    src: &'static str,
    title: &'static str,
    desc: &'static str,
}

const ART_ITEMS: &[ArtItem] = &[
    ArtItem {
        hot: "poster_destress",
        src: "poster-destress",
        title: "It’s That Time of the Year",
        desc: "Graphic poster design",
    },
    ArtItem {
        hot: "poster_ball",
        src: "poster-ball",
        title: "Enchanted Ball",
        desc: "Event poster artwork",
    },
    ArtItem {
        hot: "poster_reset",
        src: "poster-reset",
        title: "Reset in 60 seconds",
        desc: "Carousel cover design",
    },
    ArtItem {
        hot: "drawing0",
        src: "draw-2-breathe-in-a-box",
        title: "Breathe in a box",
        desc: "Wall print",
    },
    ArtItem {
        hot: "drawing1",
        src: "draw-6-go-look-at-the-sky",
        title: "Go look at the sky",
        desc: "Wall print",
    },
    ArtItem {
        hot: "drawing2",
        src: "draw-3-shake-it-out",
        title: "Shake it out",
        desc: "Wall print",
    },
    ArtItem {
        hot: "drawing3",
        src: "draw-5-look-around",
        title: "Look around",
        desc: "Wall print",
    },
    ArtItem {
        hot: "drawing4",
        src: "draw-8-do-it-together",
        title: "Do it together",
        desc: "Wall print",
    },
];

#[component]
pub fn RoomView(site: RwSignal<SiteData>, initial_slug: Option<String>) -> impl IntoView {
    let meta = RwSignal::new(Option::<RoomMeta>::None);
    let lamp_on = RwSignal::new(true);
    let zoomed = RwSignal::new(false);
    let transition_video = RwSignal::new(Option::<&'static str>::None);
    let pending_app = RwSignal::new(Option::<AppId>::None);
    let show_confirm = RwSignal::new(false);
    let art_idx = RwSignal::new(Option::<usize>::None);
    let hover_tip = RwSignal::new(Option::<(String, f64, f64)>::None);
    let toast_msg = RwSignal::new(Option::<String>::None);
    let eggs = RwSignal::new(get_eggs());
    let greeting = RwSignal::new(Option::<String>::None);
    let bear_pokes = RwSignal::new(0u32);
    let pocket_note = RwSignal::new(true);

    let show_toast = move |msg: String| {
        toast_msg.set(Some(msg));
        let toast_sig = toast_msg;
        gloo_timeout(2800, move || toast_sig.set(None));
    };

    let mark_secret = move |id: &str| {
        let updated = record_egg(id);
        eggs.set(updated);
    };

    // Load room.json metadata & optional /hi/:slug greeting
    Effect::new(move |_| {
        set_document_title("Khush XP: Khushman Gill's room");
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(m) = fetch_json::<RoomMeta>("/room/room.json").await {
                meta.set(Some(m));
            }
        });
        if let Some(slug) = initial_slug.clone() {
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!(
                    "/api/link?s={}",
                    js_sys::encode_uri_component(&slug)
                        .as_string()
                        .unwrap_or(slug)
                );
                if let Some(resp) = fetch_json::<LinkResponse>(&url).await {
                    if resp.ok && !resp.note.is_empty() {
                        greeting.set(Some(resp.note));
                    }
                }
            });
        }
    });

    let enter_computer = move |fast: bool, target: Option<AppId>| {
        play(UiSound::Click);
        radio::stop();
        pending_app.set(target);
        if fast {
            zoomed.set(true);
            mark_secret("computer");
            play(UiSound::Open);
        } else {
            transition_video.set(Some("/room/push-in.mp4"));
            mark_secret("computer");
            let z_sig = zoomed;
            let tv_sig = transition_video;
            gloo_timeout(2200, move || {
                tv_sig.set(None);
                z_sig.set(true);
                play(UiSound::Open);
            });
        }
    };

    let leave_computer = move || {
        play(UiSound::Close);
        zoomed.set(false);
        transition_video.set(Some("/room/push-out.mp4"));
        let tv_sig = transition_video;
        gloo_timeout(1500, move || {
            tv_sig.set(None);
        });
    };

    let trigger_hotspot = move |key: String| {
        mark_secret(&key);
        match key.as_str() {
            "computer" => enter_computer(false, None),
            "lanyard" => enter_computer(false, Some(AppId::Resume)),
            "camera" => enter_computer(false, Some(AppId::Projects)),
            "cube" => enter_computer(false, Some(AppId::Games)),
            "headphones" => enter_computer(false, Some(AppId::Music)),
            "lamp" | "switch" => {
                play(UiSound::Click);
                lamp_on.update(|on| *on = !*on);
            }
            "boombox" => {
                play(UiSound::Click);
                radio::toggle(move |msg| show_toast(msg));
            }
            "floppy0" | "floppy1" | "floppy2" | "floppy3" | "floppy4" | "floppy5" | "floppy6"
            | "floppy7" | "floppy8" | "floppy9" => {
                play(UiSound::Ding);
                trigger_download(CV_PDF_URL, "Khushman_Singh_Gill_CV.pdf");
                show_toast("CV.DOC saved to your downloads.".to_string());
            }
            "note0" => show_toast("hire me :)".to_string()),
            "note1" => show_toast("Done. She says hi.".to_string()),
            "bear" => {
                let n = bear_pokes.get() + 1;
                bear_pokes.set(n);
                show_toast(
                    if n >= 5 {
                        "Okay, okay. He likes you."
                    } else {
                        "He has sat through every draft."
                    }
                    .to_string(),
                );
            }
            "trophy" => show_toast("Awarded for most browser tabs open at once.".to_string()),
            "globe" => show_toast("Punjab, India · Global Scope.".to_string()),
            "robot" => {
                play(UiSound::Beep);
                show_toast("BEEP. Rust + WASM compiled. Zero errors.".to_string());
            }
            "alarm" => {
                let d = js_sys::Date::new_0();
                show_toast(format!(
                    "It is {:02}:{:02}. Great moment to send an interview invite.",
                    d.get_hours(),
                    d.get_minutes()
                ));
            }
            "mug" => show_toast("Empty. A deadline must be close.".to_string()),
            "plant" => show_toast("Still alive. I keep design systems the same way.".to_string()),
            "succulent" => show_toast("Low maintenance, high visual impact.".to_string()),
            "mags" => show_toast("Issue 01: Typography, Grids & Clean Code.".to_string()),
            "toybox" => show_toast("Old prototypes and side quests.".to_string()),
            "backpack" => show_toast("Packed for the next launch.".to_string()),
            "car0" | "car1" => show_toast("Vroom. Deployed to edge.".to_string()),
            other => {
                if let Some((idx, _)) = ART_ITEMS.iter().enumerate().find(|(_, a)| a.hot == other) {
                    art_idx.set(Some(idx));
                }
            }
        }
    };

    let hotspot_tip = |key: &str| -> &'static str {
        match key {
            "computer" => "Power on Khush XP",
            "lanyard" => "Open My Resume",
            "camera" => "See my projects",
            "cube" => "Play a game",
            "headphones" => "Open My Music",
            "lamp" | "switch" => "Switch the lamp",
            "boombox" => "Turn the radio on / off",
            "floppy0" | "floppy1" | "floppy2" | "floppy3" | "floppy4" | "floppy5" | "floppy6"
            | "floppy7" | "floppy8" | "floppy9" => "CV.DOC: take a copy",
            "note0" => "hire me :)",
            "note1" => "call mum",
            "bear" => "Hello",
            "trophy" => "Trophy",
            "globe" => "Globe",
            "robot" => "Robot",
            "alarm" => "What time is it?",
            "mug" => "Mug",
            "plant" => "Plant",
            "succulent" => "Succulent",
            "mags" => "Design notes",
            "toybox" => "Archive box",
            "backpack" => "Backpack",
            "car0" | "car1" => "Mini racer",
            other => ART_ITEMS
                .iter()
                .find(|a| a.hot == other)
                .map(|a| a.title)
                .unwrap_or("Inspect"),
        }
    };

    // Keyboard Escape handler
    let on_keydown = move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            if art_idx.get().is_some() {
                art_idx.set(None);
            } else if show_confirm.get() {
                show_confirm.set(false);
            } else if zoomed.get() {
                leave_computer();
            }
        }
    };

    view! {
        <div class="room-root" on:keydown=on_keydown tabindex="0">
            // Centered 1:1 stage showing the complete uncropped cosy room photo
            <div class="room-stage">
                <img class="room-img" src="/room/projA.jpg" alt="Khushman Gill's desk: a 90s computer in a sunlit room" />
                <img
                    class=move || if lamp_on.get() { "room-img lamp-off" } else { "room-img lamp-off is-off" }
                    src="/room/projA_off.jpg"
                    alt=""
                />
                <div class="room-sunbeam"></div>
                <div class="room-dust">
                    <span class="dust-mote" style="left:62%;top:22%;width:3px;height:3px;animation-duration:9s;"></span>
                    <span class="dust-mote" style="left:70%;top:35%;width:2px;height:2px;animation-duration:12s;"></span>
                    <span class="dust-mote" style="left:58%;top:42%;width:2.5px;height:2.5px;animation-duration:10s;"></span>
                    <span class="dust-mote" style="left:75%;top:48%;width:2px;height:2px;animation-duration:14s;"></span>
                    <span class="dust-mote" style="left:66%;top:55%;width:3px;height:3px;animation-duration:11s;"></span>
                </div>

                // Mathematically projected CRT screen preview from room.json
                {move || {
                    meta.get().and_then(|m| {
                        project_screen(&m.cam_a, m.screen.center, m.screen.w, m.screen.h).map(|r| {
                            let style = r.to_css_style();
                            view! {
                                <div
                                    class="room-crt-preview"
                                    style=style
                                    on:click=move |_| enter_computer(false, None)
                                    on:pointermove=move |e| hover_tip.set(Some(("Power on Khush XP".into(), e.client_x() as f64, e.client_y() as f64)))
                                    on:pointerleave=move |_| hover_tip.set(None)
                                >
                                    <img src="/room/desktop.jpg" alt="Khush XP desktop preview" />
                                </div>
                            }
                        })
                    })
                }}

                // Personalized /hi/:slug sticky note greeting overlay
                {move || {
                    let note = greeting.get()?;
                    let m = meta.get()?;
                    let n = m.notes.first()?;
                    let r = project_box(&m.cam_a, [n.corners[0][0], n.corners[0][1], n.corners[2][2]], [n.corners[1][0], n.corners[1][1], n.corners[0][2]])?;
                    let style = r.to_css_style();
                    Some(view! {
                        <div class="room-note-badge custom-greeting" style=style title="Personalized greeting">
                            {note}
                        </div>
                    })
                }}

                // All interactive room hotspots projected from room.json bounding boxes
                {move || {
                    meta.get().map(|m| {
                        let mut entries: Vec<_> = m.hot.into_iter().collect();
                        // Draw computer hotspot underneath smaller props
                        entries.sort_by_key(|(k, _)| if k == "computer" { 0 } else { 1 });
                        entries.into_iter().filter_map(|(key, bounds)| {
                            let r = project_box(&m.cam_a, bounds[0], bounds[1])?;
                            let style = r.to_css_style();
                            let tip_text = hotspot_tip(&key).to_string();
                            let tip_text_move = tip_text.clone();
                            let click_key = key.clone();
                            Some(view! {
                                <button
                                    class="room-hotspot"
                                    type="button"
                                    style=style
                                    aria-label=tip_text
                                    on:click=move |e| {
                                        e.stop_propagation();
                                        trigger_hotspot(click_key.clone());
                                    }
                                    on:pointermove=move |e| {
                                        hover_tip.set(Some((tip_text_move.clone(), e.client_x() as f64, e.client_y() as f64)));
                                    }
                                    on:pointerleave=move |_| hover_tip.set(None)
                                ></button>
                            })
                        }).collect_view()
                    })
                }}
            </div>

            // Pre-rendered push-in / push-out video transition
            {move || transition_video.get().map(|src| view! {
                <video
                    class="room-video"
                    src=src
                    autoplay
                    muted
                    playsinline
                    on:ended=move |_| {
                        if src.contains("push-in") {
                            transition_video.set(None);
                            zoomed.set(true);
                            play(UiSound::Open);
                        } else {
                            transition_video.set(None);
                        }
                    }
                    on:error=move |_| {
                        if src.contains("push-in") {
                            transition_video.set(None);
                            zoomed.set(true);
                        } else {
                            transition_video.set(None);
                        }
                    }
                ></video>
            })}

            // Fullscreen interactive Windows XP Desktop (pure Rust + Leptos)
            {move || zoomed.get().then(|| view! {
                <div class="room-desktop-overlay">
                    <div class="room-desktop-frame">
                        <DesktopView
                            site=site
                            skip_boot=true
                            initial_open=pending_app.get().map(|a| (a, None))
                            on_back_to_room=Callback::new(move |_| leave_computer())
                        />
                    </div>
                </div>
            })}

            // Mobile pocket notice
            <div class=move || if pocket_note.get() && !zoomed.get() { "pocket-note show" } else { "pocket-note" }>
                <span>"💻 Best on desktop — pocket mode active"</span>
                <button type="button" style="background:none;border:0;color:inherit;cursor:pointer" on:click=move |_| pocket_note.set(false)>"✕"</button>
            </div>

            // Room HUD controls
            {move || (!zoomed.get()).then(|| view! {
                <div class="room-hint">"Click the computer to power on"</div>
                <div class="room-eggs">{move || format!("Secrets found: {} / {}", eggs.get().len(), TOTAL_SECRETS)}</div>
                <button class="room-btn skip" type="button" on:click=move |_| enter_computer(true, None)>"Skip to portfolio ›"</button>
            })}
            {move || zoomed.get().then(|| view! {
                <button class="room-btn back" type="button" on:click=move |_| leave_computer()>"‹ Back to room"</button>
                <button class="room-btn full" type="button" on:click=move |_| toggle_fullscreen()>"Full screen ⤢"</button>
            })}
            <button
                class=move || if zoomed.get() { "room-btn fast zoomed" } else { "room-btn fast" }
                type="button"
                on:click=move |_| {
                    play(UiSound::Click);
                    show_confirm.set(true);
                }
            >"In a hurry? Résumé + top work"</button>

            // Hover tooltip
            {move || hover_tip.get().filter(|_| !zoomed.get()).map(|(text, x, y)| view! {
                <div class="room-tip" style=format!("left:{x:.0}px;top:{y:.0}px;")>{text}</div>
            })}

            // Toast message
            {move || toast_msg.get().map(|msg| view! {
                <div class="room-toast" role="status">{msg}</div>
            })}

            // Confirmation dialog linking to https://khushgill.vercel.app/
            {move || show_confirm.get().then(|| view! {
                <ConfirmPortfolioDialog on_close=Callback::new(move |_| show_confirm.set(false)) />
            })}

            // Artwork lightbox
            {move || art_idx.get().map(|idx| {
                let item = &ART_ITEMS[idx % ART_ITEMS.len()];
                let img_src = format!("/room/art/{}.jpg", item.src);
                let title = item.title;
                let desc = item.desc;
                view! {
                    <div class="veil" role="dialog" aria-modal="true" on:click=move |e| {
                        if e.target() == e.current_target() { art_idx.set(None); }
                    }>
                        <button class="veil-close" style="color:#fff;font-size:22px;top:16px;right:20px;" type="button" on:click=move |_| art_idx.set(None)>"✕"</button>
                        <div class="lb-wrap">
                            <img src=img_src alt=title />
                            <div class="lb-title">{title}</div>
                            <div class="lb-desc">{desc}</div>
                            <div class="lb-nav">
                                <button class="room-btn" type="button" on:click=move |_| art_idx.set(Some((idx + ART_ITEMS.len() - 1) % ART_ITEMS.len()))>"‹ Previous"</button>
                                <button class="room-btn" type="button" on:click=move |_| { art_idx.set(None); enter_computer(false, Some(AppId::Projects)); }>"More work on the computer ›"</button>
                                <button class="room-btn" type="button" on:click=move |_| art_idx.set(Some((idx + 1) % ART_ITEMS.len()))>"Next ›"</button>
                            </div>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}

pub fn gloo_timeout(ms: i32, f: impl FnOnce() + 'static) {
    use wasm_bindgen::closure::Closure;
    let Some(win) = web_sys::window() else { return };
    let cb = Closure::once_into_js(f);
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
}
