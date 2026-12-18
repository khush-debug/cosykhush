use crate::services::browser::download_text;
use leptos::prelude::*;

const WELCOME_TXT: &str = "Welcome to Khush XP\n===================\n\nHi, I'm Khushman Singh Gill (\"Khush\"), a Frontend Developer, UI/UX Designer, Brand Strategist, and Graphic Designer based in Punjab, India.\n\nDesktop shortcuts:\n  My Resume     Full CV, ready to print or download\n  My Projects   Web platforms, brand systems, and case studies\n  Games         7 playable games rewritten in Rust + WASM\n  Contact Me    Send an email directly\n  About Me      Skills, highlights, and links\n";

#[component]
pub fn NotepadApp() -> impl IntoView {
    let text = RwSignal::new(WELCOME_TXT.to_string());
    let wrap = RwSignal::new(true);

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| text.set(String::new())>"New"</button>
            <button class="xp-btn default" type="button" on:click=move |_| download_text("Welcome.txt", &text.get())>"Save .txt"</button>
            <label style="display:flex;align-items:center;gap:4px;font-size:11px;margin-left:auto;cursor:pointer;">
                <input type="checkbox" prop:checked=move || wrap.get() on:change=move |_| wrap.update(|w| *w = !*w) />
                "Word Wrap"
            </label>
        </div>
        <textarea
            class="xp-textarea"
            style=move || format!("flex:1;border:0;resize:none;font-family:Consolas,'Courier New',monospace;font-size:12.5px;padding:10px;white-space:{};", if wrap.get() { "pre-wrap" } else { "pre" })
            prop:value=move || text.get()
            on:input=move |e| text.set(event_target_value(&e))
        ></textarea>
        <div class="xp-statusbar">
            <span>{move || format!("{} chars", text.get().len())}</span>
            <span>"Welcome.txt"</span>
        </div>
    }
}
