use leptos::prelude::*;

#[component]
pub fn XpButton(
    #[prop(into)] label: String,
    #[prop(optional)] primary: bool,
    on_click: Callback<()>,
) -> impl IntoView {
    let cls = if primary { "xp-btn default" } else { "xp-btn" };
    view! {
        <button class=cls type="button" on:click=move |_| on_click.run(())>
            {label}
        </button>
    }
}
