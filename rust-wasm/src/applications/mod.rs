pub mod about;
pub mod browser;
pub mod contact;
pub mod games;
pub mod guestbook;
pub mod inbox;
pub mod media;
pub mod mines;
pub mod music;
pub mod notepad;
pub mod paint;
pub mod pinball;
pub mod projects;
pub mod recycle;
pub mod resume;
pub mod reversi;
pub mod snake;
pub mod solitaire;
pub mod typer;

use crate::core::configuration::SiteData;
use crate::core::state::{AppId, TimeOfDay, WindowInstance};
use crate::core::storage::{get_str, set_str, KEY_WELCOME};
use crate::services::audio::{play, UiSound};
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

pub fn render_app(
    win: WindowInstance,
    wm: WindowManager,
    site: RwSignal<SiteData>,
    tod: RwSignal<TimeOfDay>,
) -> AnyView {
    let uid = win.uid;
    match win.app {
        AppId::Welcome => render_welcome(wm, uid).into_any(),
        AppId::About => view! { <about::AboutApp site=site wm=wm /> }.into_any(),
        AppId::Resume => view! { <resume::ResumeApp site=site /> }.into_any(),
        AppId::Projects => view! { <projects::ProjectsApp site=site wm=wm /> }.into_any(),
        AppId::Browser => {
            view! { <browser::BrowserApp site=site wm=wm uid=uid initial_id=win.arg /> }.into_any()
        }
        AppId::Media => view! { <media::MediaApp site=site initial_id=win.arg /> }.into_any(),
        AppId::Contact => view! { <contact::ContactApp site=site wm=wm /> }.into_any(),
        AppId::Music => view! { <music::MusicApp /> }.into_any(),
        AppId::Notepad => view! { <notepad::NotepadApp /> }.into_any(),
        AppId::Recycle => view! { <recycle::RecycleApp wm=wm /> }.into_any(),
        AppId::Paint => view! { <paint::PaintApp /> }.into_any(),
        AppId::Guestbook => view! { <guestbook::GuestbookApp wm=wm /> }.into_any(),
        AppId::Games => view! { <games::GamesApp wm=wm /> }.into_any(),
        AppId::Mines => view! { <mines::MinesApp /> }.into_any(),
        AppId::Solitaire => view! { <solitaire::SolitaireApp /> }.into_any(),
        AppId::Snake => view! { <snake::SnakeApp /> }.into_any(),
        AppId::Reversi => view! { <reversi::ReversiApp /> }.into_any(),
        AppId::Typer => view! { <typer::TyperApp /> }.into_any(),
        AppId::Inbox => view! { <inbox::InboxApp /> }.into_any(),
        AppId::Pinball => view! { <pinball::PinballApp /> }.into_any(),
        AppId::Run => render_run(wm, tod, uid).into_any(),
        AppId::Settings => render_settings(tod).into_any(),
    }
}

fn render_welcome(wm: WindowManager, uid: u32) -> impl IntoView {
    let show_startup = RwSignal::new(get_str(KEY_WELCOME).as_deref() != Some("0"));
    view! {
        <div class="welcome-body">
            <div class="welcome-msg">
                <span class="welcome-ico">"📄"</span>
                <div>
                    <p class="welcome-lead">"Hi, I’m Khushman — frontend dev, UI/UX & brand strategy."</p>
                    <p class="welcome-role">
                        <strong>"Khushman Singh Gill"</strong><br />
                        "Frontend Developer · UI/UX Designer · Brand Strategist · Graphic Designer"
                    </p>
                </div>
            </div>
            <div class="welcome-row">
                <label style="display:flex;align-items:center;gap:6px;font-size:11.5px;cursor:pointer;">
                    <input
                        type="checkbox"
                        prop:checked=move || show_startup.get()
                        on:change=move |_| {
                            let next = !show_startup.get();
                            show_startup.set(next);
                            set_str(KEY_WELCOME, if next { "1" } else { "0" });
                            play(UiSound::Click);
                        }
                    />
                    "Show this at startup"
                </label>
                <div class="welcome-btns">
                    <button class="xp-btn default" type="button" on:click=move |_| { wm.close(uid); wm.open(AppId::Resume, None); }>"Open résumé"</button>
                    <button class="xp-btn" type="button" on:click=move |_| { wm.close(uid); wm.open(AppId::Projects, None); }>"Show me projects"</button>
                </div>
            </div>
        </div>
    }
}

fn render_run(wm: WindowManager, tod: RwSignal<TimeOfDay>, uid: u32) -> impl IntoView {
    let cmd = RwSignal::new(String::new());
    let run = move || {
        let raw = cmd.get().trim().to_lowercase();
        if raw.is_empty() {
            return;
        }
        match raw.as_str() {
            "help" | "?" => wm.show_balloon("Things to try", "hire · cv · work · games · music · guestbook · coffee · night · sunset · day · sudo"),
            "hire" | "hire me" | "hire khush" => {
                wm.open(AppId::Contact, None);
                wm.show_balloon("Excellent choice", "The form is open. Say hello.");
            }
            "coffee" => wm.show_balloon("Coffee", "Brewing… out of beans. Type 'hire' and I'll buy my own."),
            "day" => { tod.set(TimeOfDay::Day); set_str(crate::core::storage::KEY_TOD, "day"); }
            "sunset" => { tod.set(TimeOfDay::Sunset); set_str(crate::core::storage::KEY_TOD, "sunset"); }
            "night" => { tod.set(TimeOfDay::Night); set_str(crate::core::storage::KEY_TOD, "night"); }
            x if x.starts_with("sudo") => {
                play(UiSound::Error);
                wm.show_balloon("Access denied", "Nice try. Only Khush has admin rights here.");
            }
            other => {
                if let Some(app) = AppId::from_str_id(other) {
                    wm.open(app, None);
                } else {
                    play(UiSound::Error);
                    wm.show_balloon("Khush XP", format!("Cannot find '{other}'. Try 'help'."));
                }
            }
        }
        wm.close(uid);
    };

    view! {
        <div class="welcome-body">
            <p style="margin:0;font-size:11.5px;">"Type the name of a program, folder, or secret, and Khush XP will open it for you."</p>
            <div style="display:flex;align-items:center;gap:8px;">
                <label>"Open:"</label>
                <input
                    class="xp-input"
                    style="flex:1;"
                    placeholder="try: help"
                    prop:value=move || cmd.get()
                    on:input=move |e| cmd.set(event_target_value(&e))
                    on:keydown=move |e| { if e.key() == "Enter" { run(); } }
                />
            </div>
            <div style="display:flex;justify-content:flex-end;gap:8px;">
                <button class="xp-btn default" type="button" on:click=move |_| run()>"OK"</button>
                <button class="xp-btn" type="button" on:click=move |_| wm.close(uid)>"Cancel"</button>
            </div>
        </div>
    }
}

fn render_settings(tod: RwSignal<TimeOfDay>) -> impl IntoView {
    let pick = move |t: TimeOfDay| {
        tod.set(t);
        set_str(crate::core::storage::KEY_TOD, t.as_str());
        play(UiSound::Click);
    };
    view! {
        <div class="app-pad">
            <h3 style="margin:0 0 8px;">"Time of day on the hill"</h3>
            <p style="margin:0 0 12px;font-size:11.5px;color:#444;">"Choose the lighting preset for the Khush XP desktop wallpaper."</p>
            <div style="display:flex;gap:8px;">
                <button class=move || if tod.get() == TimeOfDay::Day { "xp-btn default" } else { "xp-btn" } type="button" on:click=move |_| pick(TimeOfDay::Day)>"☀️ Day"</button>
                <button class=move || if tod.get() == TimeOfDay::Sunset { "xp-btn default" } else { "xp-btn" } type="button" on:click=move |_| pick(TimeOfDay::Sunset)>"🌇 Sunset"</button>
                <button class=move || if tod.get() == TimeOfDay::Night { "xp-btn default" } else { "xp-btn" } type="button" on:click=move |_| pick(TimeOfDay::Night)>"🌙 Night"</button>
            </div>
            <hr style="margin:16px 0;border:0;border-top:1px solid #ccc;" />
            <p style="margin:0;font-size:11px;color:#555;">"Engine: Rust + Leptos (CSR) + WebAssembly · Built with Trunk"</p>
        </div>
    }
}
