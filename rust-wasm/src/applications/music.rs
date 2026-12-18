use crate::core::configuration::PlaylistData;
use crate::services::assets::fetch_json;
use leptos::prelude::*;

#[component]
pub fn MusicApp() -> impl IntoView {
    let playlist = RwSignal::new(Option::<PlaylistData>::None);
    let current = RwSignal::new(0usize);

    Effect::new(move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            let data = match fetch_json::<PlaylistData>("/api/spotify").await {
                Some(p) if !p.tracks.is_empty() => Some(p),
                _ => fetch_json::<PlaylistData>("/data/playlist-snapshot.json").await,
            };
            playlist.set(data);
        });
    });

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| current.update(|i| *i = i.saturating_sub(1))>"⏮ Prev"</button>
            <button class="xp-btn" type="button" on:click=move |_| {
                if let Some(p) = playlist.get() {
                    if !p.tracks.is_empty() {
                        current.update(|i| *i = (*i + 1) % p.tracks.len());
                    }
                }
            }>"Next ⏭"</button>
            <span style="margin-left:auto;font-size:11px;color:#444;">
                {move || playlist.get().map(|p| format!("{} · {}", p.name, p.owner)).unwrap_or_else(|| "Loading playlist…".into())}
            </span>
        </div>
        <div class="app-white" style="flex:1;overflow:auto;">
            <div class="mu-list">
                {move || {
                    let cur = current.get();
                    playlist.get().map(|p| {
                        p.tracks.into_iter().enumerate().map(|(idx, tr)| {
                            let mins = tr.ms / 60000;
                            let secs = (tr.ms % 60000) / 1000;
                            view! {
                                <button
                                    class=move || if idx == cur { "mu-row playing" } else { "mu-row" }
                                    type="button"
                                    on:click=move |_| current.set(idx)
                                >
                                    <span>{format!("{}. {} — {}", idx + 1, tr.title, tr.artists)}</span>
                                    <span>{format!("{mins}:{secs:02}")}</span>
                                </button>
                            }
                        }).collect_view()
                    })
                }}
            </div>
        </div>
        <div class="xp-statusbar">
            <span>{move || playlist.get().and_then(|p| p.tracks.get(current.get()).map(|t| format!("Selected: {}", t.title))).unwrap_or_else(|| "Ready".into())}</span>
            <span>"My Music"</span>
        </div>
    }
}
