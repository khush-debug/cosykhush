use crate::core::configuration::{
    resume_experience, resume_projects, resume_skills, SiteData, CV_PDF_URL,
};
use crate::services::browser::trigger_download;
use leptos::prelude::*;

#[component]
pub fn ResumeApp(site: RwSignal<SiteData>) -> impl IntoView {
    let zoom = RwSignal::new(100u32);

    let download_cv = move || {
        let custom = site.get().settings.resume_pdf_url;
        let url = if custom.is_empty() {
            CV_PDF_URL.to_string()
        } else {
            custom
        };
        trigger_download(&url, "Khushman_Singh_Gill_CV.pdf");
    };

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn default" type="button" on:click=move |_| download_cv()>"💾 Download PDF"</button>
            <button class="xp-btn" type="button" on:click=move |_| { if let Some(w) = web_sys::window() { let _ = w.print(); } }>"🖨 Print"</button>
            <span style="margin-left:auto;display:flex;align-items:center;gap:4px;">
                <button class="xp-btn" type="button" on:click=move |_| zoom.update(|z| *z = (*z).saturating_sub(10).max(70))>"−"</button>
                <span style="min-width:40px;text-align:center;">{move || format!("{}%", zoom.get())}</span>
                <button class="xp-btn" type="button" on:click=move |_| zoom.update(|z| *z = (*z + 10).min(140))>"+"</button>
            </span>
        </div>
        <div class="app-pad" style="background:#808080;">
            <div class="cv-sheet" style=move || format!("font-size:{}%;", zoom.get())>
                <h1>{move || site.get().settings.display_name}</h1>
                <div class="cv-tag">{move || format!("{} · {} · {}", site.get().settings.role, site.get().settings.location, site.get().settings.contact_email)}</div>
                <h2>"Summary"</h2>
                <p style="margin:0;font-size:11.5px;">{move || site.get().settings.about}</p>
                <h2>"Experience"</h2>
                {resume_experience().iter().map(|item| view! {
                    <div class="cv-item">
                        <div class="cv-item-head"><span>{item.title}</span><span>{item.dates}</span></div>
                        <div class="cv-item-sub">{format!("{} · {}", item.org, item.location)}</div>
                        <ul>{item.bullets.iter().map(|b| view! { <li>{*b}</li> }).collect_view()}</ul>
                    </div>
                }).collect_view()}
                <h2>"Selected Projects"</h2>
                {resume_projects().iter().map(|item| view! {
                    <div class="cv-item">
                        <div class="cv-item-head"><span>{item.title}</span><span>{item.dates}</span></div>
                        <div class="cv-item-sub">{format!("{} · {}", item.org, item.location)}</div>
                        <ul>{item.bullets.iter().map(|b| view! { <li>{*b}</li> }).collect_view()}</ul>
                    </div>
                }).collect_view()}
                <h2>"Skills & Tools"</h2>
                <ul>
                    {resume_skills().iter().map(|g| view! {
                        <li><strong>{g.label} ": "</strong>{g.items.join(", ")}</li>
                    }).collect_view()}
                </ul>
            </div>
        </div>
        <div class="xp-statusbar">
            <span>"Khushman_Singh_Gill_CV.pdf"</span>
            <span>"Ready"</span>
        </div>
    }
}
