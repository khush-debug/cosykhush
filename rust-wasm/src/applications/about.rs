use crate::core::configuration::{
    highlight_cards, resume_stats, skill_chips, SiteData, GITHUB_URL, INSTAGRAM_URL, PORTFOLIO_URL,
};
use crate::core::state::AppId;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn AboutApp(site: RwSignal<SiteData>, wm: WindowManager) -> impl IntoView {
    view! {
        <div class="app-pad">
            <div class="about-hero">
                <div class="about-avatar">"👨‍💻"</div>
                <div>
                    <h2 style="margin:0;font-size:18px;">{move || site.get().settings.display_name}</h2>
                    <div style="font-size:11.5px;opacity:.92;margin-top:2px;">{move || site.get().settings.role}</div>
                    <div style="font-size:11px;opacity:.82;margin-top:2px;">"📍 " {move || site.get().settings.location}</div>
                </div>
            </div>
            <p style="font-size:12px;line-height:1.5;margin:0 0 12px;">{move || site.get().settings.about}</p>
            <div class="about-stats">
                {resume_stats().iter().map(|s| view! {
                    <div class="stat-card">
                        <div class="stat-n">{s.value}</div>
                        <div class="stat-l">{s.label}</div>
                    </div>
                }).collect_view()}
            </div>
            <h4 style="margin:10px 0 4px;">"Selected Highlights"</h4>
            <div class="highlight-grid">
                {highlight_cards().iter().map(|c| view! {
                    <div class="highlight-card">
                        <strong style="font-size:12px;display:block;margin-bottom:2px;">{c.title}</strong>
                        <span style="font-size:11px;color:#444;">{c.text}</span>
                    </div>
                }).collect_view()}
            </div>
            <h4 style="margin:10px 0 4px;">"Core Skills"</h4>
            <div class="chip-list">
                {skill_chips().iter().map(|c| view! { <span class="chip">{*c}</span> }).collect_view()}
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:14px;">
                <button class="xp-btn default" type="button" on:click=move |_| wm.open(AppId::Resume, None)>"📄 View Résumé"</button>
                <button class="xp-btn" type="button" on:click=move |_| wm.open(AppId::Contact, None)>"✉️ Contact Me"</button>
                <a class="xp-btn" href=PORTFOLIO_URL target="_blank" rel="noopener">"🌐 Main Portfolio"</a>
                <a class="xp-btn" href=GITHUB_URL target="_blank" rel="noopener">"💻 GitHub"</a>
                <a class="xp-btn" href=INSTAGRAM_URL target="_blank" rel="noopener">"📸 Instagram"</a>
            </div>
        </div>
    }
}
