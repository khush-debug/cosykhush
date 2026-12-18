use crate::core::storage::{get_u32, set_u32_max, KEY_INBOX_BEST};
use crate::services::audio::{play, UiSound};
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[component]
pub fn InboxApp() -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let score = RwSignal::new(0u32);
    let best = RwSignal::new(get_u32(KEY_INBOX_BEST));
    let paddle_x = RwSignal::new(160.0_f64);
    let ball = RwSignal::new((200.0_f64, 240.0_f64, 3.2_f64, -3.2_f64));
    let bricks = RwSignal::new(vec![true; 24]);

    let reset = move || {
        score.set(0);
        ball.set((200.0, 240.0, 3.2, -3.2));
        bricks.set(vec![true; 24]);
    };

    Effect::new(move |_| {
        let cb = Closure::<dyn Fn()>::new(move || {
            let Some(c_el) = canvas_ref.get() else { return };
            let c: HtmlCanvasElement = c_el.into();
            let Ok(Some(ctx_obj)) = c.get_context("2d") else {
                return;
            };
            let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
                return;
            };

            let (mut bx, mut by, mut vx, mut vy) = ball.get_untracked();
            bx += vx;
            by += vy;
            if bx < 8.0 || bx > 392.0 {
                vx = -vx;
            }
            if by < 8.0 {
                vy = -vy;
            }
            let px = paddle_x.get_untracked();
            if by >= 324.0 && by <= 338.0 && bx >= px && bx <= px + 76.0 {
                vy = -vy.abs();
                play(UiSound::Click);
            }
            if by > 356.0 {
                bx = 200.0;
                by = 220.0;
                vy = -3.2;
            }
            let mut br = bricks.get_untracked();
            for (i, alive) in br.iter_mut().enumerate() {
                if !*alive {
                    continue;
                }
                let rx = 18.0 + (i % 6) as f64 * 62.0;
                let ry = 26.0 + (i / 6) as f64 * 26.0;
                if bx >= rx && bx <= rx + 54.0 && by >= ry && by <= ry + 18.0 {
                    *alive = false;
                    vy = -vy;
                    let s = score.get_untracked() + 10;
                    score.set(s);
                    best.set(set_u32_max(KEY_INBOX_BEST, s));
                    play(UiSound::Ding);
                    break;
                }
            }
            if br.iter().all(|&a| !a) {
                br = vec![true; 24];
            }
            bricks.set(br.clone());
            ball.set((bx, by, vx, vy));

            ctx.set_fill_style_str("#0f1722");
            ctx.fill_rect(0.0, 0.0, 400.0, 360.0);
            for (i, &alive) in br.iter().enumerate() {
                if !alive {
                    continue;
                }
                ctx.set_fill_style_str(if i < 6 {
                    "#ef5350"
                } else if i < 12 {
                    "#ff9800"
                } else {
                    "#42a5f5"
                });
                ctx.fill_rect(
                    18.0 + (i % 6) as f64 * 62.0,
                    26.0 + (i / 6) as f64 * 26.0,
                    54.0,
                    18.0,
                );
            }
            ctx.set_fill_style_str("#fff");
            ctx.fill_rect(px, 330.0, 76.0, 10.0);
            ctx.set_fill_style_str("#ffd23a");
            ctx.begin_path();
            let _ = ctx.arc(bx, by, 7.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
        });
        let id = web_sys::window().and_then(|w| {
            w.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                16,
            )
            .ok()
        });
        cb.forget();
        on_cleanup(move || {
            if let (Some(w), Some(iid)) = (web_sys::window(), id) {
                w.clear_interval_with_handle(iid);
            }
        });
    });

    view! {
        <div class="game-canvas-wrap">
            <div style="display:flex;gap:14px;font-size:12px;">
                <span>{move || format!("Unread cleared: {}", score.get())}</span>
                <span>{move || format!("Best: {}", best.get())}</span>
                <button class="xp-btn" type="button" on:click=move |_| reset()>"Reset"</button>
            </div>
            <canvas
                node_ref=canvas_ref
                class="game-canvas"
                width="400"
                height="360"
                on:pointermove=move |e| {
                    if let Some(el) = canvas_ref.get() {
                        let c: HtmlCanvasElement = el.into();
                        let r = c.get_bounding_client_rect();
                        let x = (e.client_x() as f64 - r.left()) * (400.0 / r.width().max(1.0));
                        paddle_x.set((x - 38.0).clamp(0.0, 324.0));
                    }
                }
            ></canvas>
            <div style="font-size:11px;opacity:.75;">"Move mouse or drag finger to clear unread mail."</div>
        </div>
    }
}
