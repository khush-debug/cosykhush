use crate::core::configuration::{SiteData, CONTACT_EMAIL};
use crate::services::assets::post_json;
use crate::services::audio::{play, UiSound};
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn ContactApp(site: RwSignal<SiteData>, wm: WindowManager) -> impl IntoView {
    let from = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let message = RwSignal::new(String::new());
    let sending = RwSignal::new(false);
    let status = RwSignal::new(String::new());

    let submit = move |e: web_sys::SubmitEvent| {
        e.prevent_default();
        let f = from.get().trim().to_string();
        let s = subject.get().trim().to_string();
        let m = message.get().trim().to_string();
        if !f.contains('@') || f.is_empty() || m.is_empty() {
            play(UiSound::Error);
            status.set("Please enter a valid email address and message.".into());
            return;
        }
        sending.set(true);
        status.set("Sending message…".into());
        wasm_bindgen_futures::spawn_local(async move {
            let payload = serde_json::json!({
                "from": f,
                "subject": if s.is_empty() { "Portfolio inquiry" } else { &s },
                "message": m,
                "website": ""
            });
            let res = post_json("/api/contact", &payload.to_string()).await;
            sending.set(false);
            match res {
                Some((200, _)) => {
                    play(UiSound::Ding);
                    from.set(String::new());
                    subject.set(String::new());
                    message.set(String::new());
                    status.set("Message sent! Thanks for reaching out.".into());
                    wm.show_balloon("Message sent", "Khushman will reply soon.");
                }
                _ => {
                    let mailto = format!(
                        "mailto:{CONTACT_EMAIL}?subject={}",
                        js_sys::encode_uri_component(&s)
                            .as_string()
                            .unwrap_or_default()
                    );
                    status.set(format!("Opening mail fallback: {CONTACT_EMAIL}"));
                    crate::services::browser::open_url(&mailto, false);
                }
            }
        });
    };

    view! {
        <form class="app-pad" style="display:flex;flex-direction:column;gap:8px;" on:submit=submit>
            <div style="display:flex;align-items:center;gap:8px;">
                <strong style="width:62px;">"To:"</strong>
                <span class="chip">{move || format!("{} ({})", site.get().settings.display_name, site.get().settings.contact_email)}</span>
            </div>
            <label style="display:flex;align-items:center;gap:8px;">
                <span style="width:62px;">"From:"</span>
                <input class="xp-input" style="flex:1;" type="email" required placeholder="you@company.com" prop:value=move || from.get() on:input=move |e| from.set(event_target_value(&e)) />
            </label>
            <label style="display:flex;align-items:center;gap:8px;">
                <span style="width:62px;">"Subject:"</span>
                <input class="xp-input" style="flex:1;" placeholder="Website / Brand Inquiry" prop:value=move || subject.get() on:input=move |e| subject.set(event_target_value(&e)) />
            </label>
            <textarea class="xp-textarea" style="flex:1;min-height:140px;resize:vertical;" required placeholder="Tell me about your project…" prop:value=move || message.get() on:input=move |e| message.set(event_target_value(&e))></textarea>
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <span style="font-size:11px;color:#003c9d;">{move || status.get()}</span>
                <button class="xp-btn default" type="submit" disabled=move || sending.get()>"Send Message"</button>
            </div>
        </form>
    }
}
