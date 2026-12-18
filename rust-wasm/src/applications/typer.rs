use crate::core::storage::{get_u32, set_u32_max, KEY_TYPER_BEST};
use crate::services::audio::{play, UiSound};
use leptos::prelude::*;

const HEADLINES: &[&str] = &[
    "rust compiled cleanly to webassembly",
    "design systems scale faster with tokens",
    "typography sets the tone before reading",
    "clean layouts beat cluttered dashboards",
    "ship thoughtful websites with fast motion",
    "minimal code delivers maximum reliability",
];

#[component]
pub fn TyperApp() -> impl IntoView {
    let idx = RwSignal::new(0usize);
    let typed = RwSignal::new(String::new());
    let score = RwSignal::new(0u32);
    let best = RwSignal::new(get_u32(KEY_TYPER_BEST));

    let current = move || HEADLINES[idx.get() % HEADLINES.len()];

    let on_input = move |e: web_sys::Event| {
        let val = event_target_value(&e);
        if val == current() {
            let s = score.get_untracked() + 1;
            score.set(s);
            best.set(set_u32_max(KEY_TYPER_BEST, s));
            typed.set(String::new());
            idx.update(|i| *i = (*i + 1) % HEADLINES.len());
            play(UiSound::Ding);
        } else {
            typed.set(val);
        }
    };

    view! {
        <div class="app-pad" style="display:flex;flex-direction:column;gap:14px;background:#1e2633;color:#fff;">
            <div style="display:flex;justify-content:space-between;font-size:12px;">
                <span>{move || format!("Headlines cleared: {}", score.get())}</span>
                <span>{move || format!("Best: {}", best.get())}</span>
            </div>
            <div style="background:#0f1722;border:2px solid #4d8ff5;border-radius:6px;padding:18px;font-family:monospace;font-size:17px;letter-spacing:0.5px;">
                {move || current()}
            </div>
            <input
                class="xp-input"
                style="font-family:monospace;font-size:15px;padding:10px;"
                placeholder="Type the headline above exactly…"
                prop:value=move || typed.get()
                on:input=on_input
            />
            <div style="display:flex;gap:8px;">
                <button class="xp-btn" type="button" on:click=move |_| { typed.set(String::new()); idx.update(|i| *i = (*i + 1) % HEADLINES.len()); }>"Skip Headline"</button>
                <button class="xp-btn" type="button" on:click=move |_| { score.set(0); typed.set(String::new()); }>"Reset Score"</button>
            </div>
        </div>
    }
}
