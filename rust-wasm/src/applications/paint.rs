use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const COLORS: &[&str] = &[
    "#000000", "#808080", "#800000", "#ff0000", "#ff7a1a", "#ffd23a", "#008000", "#00a86b",
    "#008080", "#0054e3", "#000080", "#800080", "#ff69b4", "#ffffff",
];

#[component]
pub fn PaintApp() -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let color = RwSignal::new("#0054e3".to_string());
    let size = RwSignal::new(4.0_f64);
    let drawing = RwSignal::new(false);
    let last_pt = RwSignal::new(Option::<(f64, f64)>::None);

    let get_ctx = move || -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
        let c: HtmlCanvasElement = canvas_ref.get()?.into();
        let ctx = c
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        Some((c, ctx))
    };

    Effect::new(move |_| {
        if let Some((c, ctx)) = get_ctx() {
            ctx.set_fill_style_str("#ffffff");
            ctx.fill_rect(0.0, 0.0, c.width() as f64, c.height() as f64);
        }
    });

    let canvas_coords = move |e: &web_sys::PointerEvent| -> Option<(f64, f64)> {
        let c: HtmlCanvasElement = canvas_ref.get()?.into();
        let rect = c.get_bounding_client_rect();
        let x = (e.client_x() as f64 - rect.left()) * (c.width() as f64 / rect.width().max(1.0));
        let y = (e.client_y() as f64 - rect.top()) * (c.height() as f64 / rect.height().max(1.0));
        Some((x, y))
    };

    let stroke_to = move |x: f64, y: f64| {
        if let Some((_, ctx)) = get_ctx() {
            ctx.set_stroke_style_str(&color.get_untracked());
            ctx.set_line_width(size.get_untracked());
            ctx.set_line_cap("round");
            ctx.set_line_join("round");
            ctx.begin_path();
            if let Some((lx, ly)) = last_pt.get_untracked() {
                ctx.move_to(lx, ly);
            } else {
                ctx.move_to(x, y);
            }
            ctx.line_to(x, y);
            ctx.stroke();
            last_pt.set(Some((x, y)));
        }
    };

    view! {
        <div class="xp-toolbar">
            <div class="paint-palette">
                {COLORS.iter().map(|c| {
                    let cs = c.to_string();
                    let cs_cmp = cs.clone();
                    let bg = format!("background:{c};");
                    view! {
                        <button
                            class=move || if color.get() == cs_cmp { "paint-swatch active" } else { "paint-swatch" }
                            type="button"
                            style=bg
                            on:click=move |_| color.set(cs.clone())
                        ></button>
                    }
                }).collect_view()}
            </div>
            <input type="range" min="1" max="24" prop:value=move || size.get().to_string() on:input=move |e| {
                if let Ok(v) = event_target_value(&e).parse::<f64>() { size.set(v); }
            } />
            <button class="xp-btn" type="button" on:click=move |_| color.set("#ffffff".into())>"Eraser"</button>
            <button class="xp-btn" type="button" on:click=move |_| {
                if let Some((c, ctx)) = get_ctx() {
                    ctx.set_fill_style_str("#ffffff");
                    ctx.fill_rect(0.0, 0.0, c.width() as f64, c.height() as f64);
                }
            }>"Clear"</button>
        </div>
        <div class="app-pad" style="display:flex;align-items:center;justify-content:center;background:#808080;">
            <canvas
                node_ref=canvas_ref
                class="paint-canvas"
                width="580"
                height="370"
                on:pointerdown=move |e| {
                    drawing.set(true);
                    if let Some((x, y)) = canvas_coords(&e) {
                        last_pt.set(Some((x, y)));
                        stroke_to(x, y);
                    }
                }
                on:pointermove=move |e| {
                    if drawing.get_untracked() {
                        if let Some((x, y)) = canvas_coords(&e) { stroke_to(x, y); }
                    }
                }
                on:pointerup=move |_| { drawing.set(false); last_pt.set(None); }
                on:pointerleave=move |_| { drawing.set(false); last_pt.set(None); }
            ></canvas>
        </div>
    }
}
