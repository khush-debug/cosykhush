use crate::core::state::AppId;
use crate::windows::manager::WindowManager;
use leptos::prelude::*;

#[component]
pub fn RecycleApp(wm: WindowManager) -> impl IntoView {
    let items = RwSignal::new(vec![
        ("final_v2_REALLY_FINAL.fig", "Design draft", "4.2 MB"),
        ("unused_gradient_pack.css", "CSS experiment", "18 KB"),
        ("overengineered_tooltip.js", "Replaced by Rust", "3 KB"),
        ("lorem_ipsum_copy.txt", "Old placeholder", "1 KB"),
    ]);

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| {
                items.set(Vec::new());
                wm.show_balloon("Recycle Bin", "All old drafts cleared.");
            }>"Empty Recycle Bin"</button>
            <button class="xp-btn" type="button" on:click=move |_| {
                items.set(vec![
                    ("final_v2_REALLY_FINAL.fig", "Design draft", "4.2 MB"),
                    ("unused_gradient_pack.css", "CSS experiment", "18 KB"),
                    ("overengineered_tooltip.js", "Replaced by Rust", "3 KB"),
                    ("lorem_ipsum_copy.txt", "Old placeholder", "1 KB"),
                ]);
            }>"Restore Items"</button>
        </div>
        <div class="app-white app-pad">
            {move || {
                let list = items.get();
                if list.is_empty() {
                    view! { <p style="color:#666;font-size:12px;">"Recycle Bin is empty."</p> }.into_any()
                } else {
                    view! {
                        <table style="width:100%;border-collapse:collapse;font-size:11.5px;">
                            <thead>
                                <tr style="background:#ece9d8;text-align:left;">
                                    <th style="padding:6px;border-bottom:1px solid #ccc;">"Name"</th>
                                    <th style="padding:6px;border-bottom:1px solid #ccc;">"Type"</th>
                                    <th style="padding:6px;border-bottom:1px solid #ccc;">"Size"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {list.into_iter().map(|(n, t, s)| view! {
                                    <tr>
                                        <td style="padding:6px;border-bottom:1px solid #eee;">"📄 " {n}</td>
                                        <td style="padding:6px;border-bottom:1px solid #eee;color:#555;">{t}</td>
                                        <td style="padding:6px;border-bottom:1px solid #eee;color:#555;">{s}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }
            }}
            <div style="margin-top:12px;">
                <button class="xp-btn" type="button" on:click=move |_| wm.open(AppId::Projects, None)>"See shipped work instead ›"</button>
            </div>
        </div>
    }
}
