use crate::core::configuration::SiteData;
use crate::core::state::AppId;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn ProjectsApp(site: RwSignal<SiteData>, wm: WindowManager) -> impl IntoView {
    let selected_cat = RwSignal::new("All".to_string());

    let categories = move || {
        let mut cats = vec!["All".to_string()];
        for p in site.get().projects {
            if p.visible && !p.category.is_empty() && !cats.contains(&p.category) {
                cats.push(p.category);
            }
        }
        cats
    };

    let visible_projects = move || {
        let filter = selected_cat.get();
        site.get()
            .projects
            .into_iter()
            .filter(|p| p.visible && (filter == "All" || p.category == filter))
            .collect::<Vec<_>>()
    };

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| selected_cat.set("All".into())>"📁 All Projects"</button>
            <button class="xp-btn" type="button" on:click=move |_| wm.open(AppId::Browser, None)>"🌐 Open Khush Explorer"</button>
        </div>
        <div class="proj-layout">
            <div class="proj-side">
                <h4>"Categories"</h4>
                {move || categories().into_iter().map(|c| {
                    let c_click = c.clone();
                    let c_cls = c.clone();
                    view! {
                        <button
                            class=move || if selected_cat.get() == c_cls { "active" } else { "" }
                            type="button"
                            on:click=move |_| selected_cat.set(c_click.clone())
                        >{c}</button>
                    }
                }).collect_view()}
            </div>
            <div class="proj-grid">
                {move || visible_projects().into_iter().map(|p| {
                    let pid = p.id.clone();
                    let kind = p.kind.clone();
                    let url = p.url.clone();
                    view! {
                        <div class="proj-card" on:click=move |_| {
                            if kind == "video" || kind == "image" {
                                wm.open(AppId::Media, Some(pid.clone()));
                            } else {
                                wm.open(AppId::Browser, Some(pid.clone()));
                            }
                        }>
                            <span class="proj-cat">{format!("{} · {}", p.category, p.year)}</span>
                            <div class="proj-title">{p.title}</div>
                            <div class="proj-desc">{p.description}</div>
                            <div style="display:flex;gap:6px;margin-top:4px;">
                                <button class="xp-btn default" type="button">"Open"</button>
                                <a class="xp-btn" href=url target="_blank" rel="noopener" on:click=move |e| e.stop_propagation()>"↗ Live"</a>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
        <div class="xp-statusbar">
            <span>{move || format!("{} project(s)", visible_projects().len())}</span>
            <span>"My Computer"</span>
        </div>
    }
}
