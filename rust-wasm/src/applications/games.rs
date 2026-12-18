use crate::core::state::AppId;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

const GAMES: &[(AppId, &str)] = &[
    (AppId::Mines, "Mines"),
    (AppId::Solitaire, "Solitaire"),
    (AppId::Snake, "Grass Snake"),
    (AppId::Reversi, "Reversi"),
    (AppId::Typer, "Headline Rush"),
    (AppId::Inbox, "Inbox Zero"),
    (AppId::Pinball, "Pinball"),
];

#[component]
pub fn GamesApp(wm: WindowManager) -> impl IntoView {
    view! {
        <div class="games-grid">
            {GAMES.iter().map(|&(app, label)| view! {
                <button class="game-tile" type="button" on:click=move |_| wm.open(app, None)>
                    <span class="g-ico">{app.icon()}</span>
                    <span>{label}</span>
                </button>
            }).collect_view()}
        </div>
        <div class="xp-statusbar">
            <span>"7 games (pure Rust + WASM)"</span>
            <span>"Games"</span>
        </div>
    }
}
