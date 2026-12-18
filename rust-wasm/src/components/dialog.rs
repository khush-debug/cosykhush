use leptos::prelude::*;

#[component]
pub fn ConfirmPortfolioDialog(on_close: Callback<()>) -> impl IntoView {
    view! {
        <div
            class="veil"
            role="dialog"
            aria-modal="true"
            aria-label="Open main portfolio"
            on:click=move |e| {
                if e.target() == e.current_target() {
                    on_close.run(());
                }
            }
        >
            <div class="lane-card">
                <button class="veil-close" type="button" aria-label="Close" on:click=move |_| on_close.run(())>"✕"</button>
                <h1>"Open main portfolio?"</h1>
                <p class="role">"https://khushgill.vercel.app/"</p>
                <p class="about">"Continue to Khushman Singh Gill’s full portfolio for résumé, services, and selected works."</p>
                <div class="row">
                    <a
                        class="go primary"
                        href="https://khushgill.vercel.app/"
                        on:click=move |_| on_close.run(())
                    >"Confirm ›"</a>
                    <button class="go" type="button" on:click=move |_| on_close.run(())>"Cancel"</button>
                </div>
            </div>
        </div>
    }
}
