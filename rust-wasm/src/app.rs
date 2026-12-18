use crate::core::configuration::{default_site_data, SiteData};
use crate::core::events::current_route;
use crate::core::state::Route;
use crate::desktop::desktop::DesktopView;
use crate::room::environment::RoomView;
use crate::services::assets::fetch_json;
use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    let site = RwSignal::new(default_site_data());
    let route = current_route();

    // Load live /api/site with fallback to static /data/site.json
    Effect::new(move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = match fetch_json::<SiteData>("/api/site").await {
                Some(d) if !d.projects.is_empty() => Some(d),
                _ => fetch_json::<SiteData>("/data/site.json").await,
            };
            if let Some(data) = loaded {
                site.set(data);
            }
        });
    });

    match route {
        Route::Desktop { open, skip_boot } => view! {
            <DesktopView site=site skip_boot=skip_boot initial_open=open />
        }
        .into_any(),
        Route::Room { slug } => view! {
            <RoomView site=site initial_slug=slug />
        }
        .into_any(),
    }
}
