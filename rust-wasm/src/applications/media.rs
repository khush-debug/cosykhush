use crate::core::configuration::SiteData;
use leptos::prelude::*;

#[component]
pub fn MediaApp(site: RwSignal<SiteData>, initial_id: Option<String>) -> impl IntoView {
    let media_items = move || {
        site.get()
            .projects
            .into_iter()
            .filter(|p| p.kind == "video" || p.kind == "image")
            .collect::<Vec<_>>()
    };

    let selected = RwSignal::new(initial_id);

    view! {
        <div class="app-pad" style="background:#10141d;color:#eef2ff;">
            <h3 style="margin:0 0 10px;">"Media Player"</h3>
            {move || {
                let items = media_items();
                if items.is_empty() {
                    view! {
                        <p style="font-size:12px;opacity:.8;">"No standalone video/image projects configured yet. All web projects open in Khush Explorer."</p>
                    }.into_any()
                } else {
                    let cur = selected.get().and_then(|id| items.iter().find(|p| p.id == id).cloned()).or_else(|| items.first().cloned());
                    view! {
                        <div style="display:flex;flex-direction:column;gap:10px;">
                            {cur.map(|p| {
                                if p.kind == "video" {
                                    view! { <video controls src=p.url style="width:100%;max-height:320px;background:#000;"></video> }.into_any()
                                } else {
                                    view! { <img src=p.url alt=p.title style="max-width:100%;max-height:320px;object-fit:contain;" /> }.into_any()
                                }
                            })}
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
