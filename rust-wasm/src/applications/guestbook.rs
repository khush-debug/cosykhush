use crate::core::configuration::GuestbookEntry;
use crate::services::assets::{fetch_json, post_json};
use crate::services::audio::{play, UiSound};
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn GuestbookApp(wm: WindowManager) -> impl IntoView {
    let entries = RwSignal::new(Vec::<GuestbookEntry>::new());
    let name = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());

    Effect::new(move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(list) = fetch_json::<Vec<GuestbookEntry>>("/api/guestbook").await {
                entries.set(list);
            }
        });
    });

    let submit = move |e: web_sys::SubmitEvent| {
        e.prevent_default();
        let n = name.get().trim().to_string();
        let m = msg.get().trim().to_string();
        if m.is_empty() {
            return;
        }
        let author = if n.is_empty() {
            "Visitor".to_string()
        } else {
            n
        };
        wasm_bindgen_futures::spawn_local(async move {
            let payload = serde_json::json!({ "name": author, "message": m });
            let _ = post_json("/api/guestbook", &payload.to_string()).await;
            entries.update(|list| {
                list.insert(
                    0,
                    GuestbookEntry {
                        id: js_sys::Date::now().to_string(),
                        name: author,
                        message: m,
                        created_at: "just now".into(),
                    },
                );
            });
            name.set(String::new());
            msg.set(String::new());
            play(UiSound::Ding);
            status.set("Signed the guestbook!".into());
            wm.show_balloon("Guestbook", "Thanks for stopping by!");
        });
    };

    view! {
        <form class="xp-toolbar" style="gap:6px;" on:submit=submit>
            <input class="xp-input" style="width:120px;" placeholder="Your name" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
            <input class="xp-input" style="flex:1;min-width:140px;" required placeholder="Leave a note…" prop:value=move || msg.get() on:input=move |e| msg.set(event_target_value(&e)) />
            <button class="xp-btn default" type="submit">"Sign"</button>
        </form>
        <div class="app-white app-pad">
            {move || (!status.get().is_empty()).then(|| view! { <p style="margin:0 0 8px;color:#0054e3;font-size:11.5px;">{status.get()}</p> })}
            {move || {
                let list = entries.get();
                if list.is_empty() {
                    view! { <p style="color:#666;font-size:12px;">"Be the first to sign the Khush XP guestbook!"</p> }.into_any()
                } else {
                    view! {
                        <div style="display:flex;flex-direction:column;gap:8px;">
                            {list.into_iter().map(|e| view! {
                                <div class="highlight-card">
                                    <strong>{e.name}</strong>
                                    <span style="font-size:10px;color:#777;margin-left:8px;">{e.created_at}</span>
                                    <div style="font-size:12px;margin-top:3px;">{e.message}</div>
                                </div>
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
