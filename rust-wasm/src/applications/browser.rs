use crate::core::configuration::SiteData;
use crate::core::state::AppId;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn BrowserApp(
    site: RwSignal<SiteData>,
    wm: WindowManager,
    uid: u32,
    initial_id: Option<String>,
) -> impl IntoView {
    let active_id = RwSignal::new(initial_id);
    let addr_input = RwSignal::new(match active_id.get_untracked() {
        Some(ref id) => format!("http://www.khush.xp/projects/{id}"),
        None => "http://www.khush.xp/".to_string(),
    });

    let active_project = move || {
        let id = active_id.get()?;
        site.get().projects.into_iter().find(|p| p.id == id)
    };

    Effect::new(move |_| {
        if let Some(p) = active_project() {
            wm.set_title(uid, format!("{} - Khush Explorer", p.title));
            addr_input.set(format!("http://www.khush.xp/projects/{}", p.id));
        } else {
            wm.set_title(uid, "Khush Explorer".to_string());
            addr_input.set("http://www.khush.xp/".to_string());
        }
    });

    let go = move || {
        let raw = addr_input.get().trim().to_lowercase();
        if let Some(slug) = raw
            .strip_prefix("http://www.khush.xp/projects/")
            .or_else(|| raw.strip_prefix("www.khush.xp/projects/"))
        {
            active_id.set(Some(slug.trim_matches('/').to_string()));
        } else {
            active_id.set(None);
        }
    };

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| active_id.set(None)>"🏠 Home"</button>
            <button class="xp-btn" type="button" on:click=move |_| wm.open(AppId::Projects, None)>"📁 My Projects"</button>
            <div class="br-addr">
                <span style="font-size:11px;color:#555;">"Address"</span>
                <input
                    class="xp-input"
                    prop:value=move || addr_input.get()
                    on:input=move |e| addr_input.set(event_target_value(&e))
                    on:keydown=move |e| { if e.key() == "Enter" { go(); } }
                />
                <button class="xp-btn" type="button" on:click=move |_| go()>"Go"</button>
            </div>
        </div>
        {move || {
            if let Some(p) = active_project() {
                view! {
                    <iframe class="br-frame" src=p.url title=p.title sandbox="allow-scripts allow-same-origin allow-forms allow-popups"></iframe>
                }.into_any()
            } else {
                view! {
                    <div class="app-white app-pad">
                        <h2 style="margin:0 0 6px;color:#003c9d;">"Welcome to Khush Explorer"</h2>
                        <p style="margin:0 0 14px;font-size:12px;color:#444;">"Web development, UI/UX, and brand work by Khushman Singh Gill. Pick a project below to preview it inside the browser."</p>
                        <div class="proj-grid" style="padding:0;">
                            {site.get().projects.into_iter().filter(|p| p.visible).map(|p| {
                                let pid = p.id.clone();
                                view! {
                                    <div class="proj-card" on:click=move |_| active_id.set(Some(pid.clone()))>
                                        <span class="proj-cat">{format!("{} · {}", p.category, p.year)}</span>
                                        <div class="proj-title">{p.title}</div>
                                        <div class="proj-desc">{p.description}</div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any()
            }
        }}
        <div class="xp-statusbar">
            <span>"Done"</span>
            <span>"Khush XP"</span>
        </div>
    }
}
