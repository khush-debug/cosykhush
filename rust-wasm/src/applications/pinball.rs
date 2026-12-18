use crate::core::storage::{get_u32, set_u32_max, KEY_PINBALL_HI};
use crate::services::audio::{play, UiSound};
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const BUMPERS: &[(f64, f64, f64)] = &[
    (115.0, 120.0, 22.0),
    (245.0, 120.0, 22.0),
    (180.0, 185.0, 24.0),
];

#[component]
pub fn PinballApp() -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let score = RwSignal::new(0u32);
    let best = RwSignal::new(get_u32(KEY_PINBALL_HI));
    let ball = RwSignal::new((310.0_f64, 380.0_f64, -2.6_f64, -8.5_f64));
    let left_up = RwSignal::new(false);
    let right_up = RwSignal::new(false);

    let launch = move || {
        ball.set((
            310.0,
            380.0,
            -2.4 - js_sys::Math::random() * 1.6,
            -8.8 - js_sys::Math::random() * 1.8,
        ));
        play(UiSound::Beep);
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

            let (mut x, mut y, mut vx, mut vy) = ball.get_untracked();
            vy += 0.16; // gravity
            x += vx;
            y += vy;

            if x < 14.0 {
                x = 14.0;
                vx = vx.abs() * 0.92;
            }
            if x > 346.0 {
                x = 346.0;
                vx = -vx.abs() * 0.92;
            }
            if y < 14.0 {
                y = 14.0;
                vy = vy.abs() * 0.9;
            }

            // Bumpers
            for &(bx, by, r) in BUMPERS {
                let dx = x - bx;
                let dy = y - by;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < r + 9.0 && dist > 0.01 {
                    let nx = dx / dist;
                    let ny = dy / dist;
                    x = bx + nx * (r + 10.0);
                    y = by + ny * (r + 10.0);
                    vx = nx * 5.8;
                    vy = ny * 5.8;
                    let s = score.get_untracked() + 100;
                    score.set(s);
                    best.set(set_u32_max(KEY_PINBALL_HI, s));
                    play(UiSound::Ding);
                }
            }

            // Flippers bounce
            if y > 382.0 && y < 404.0 && x > 80.0 && x < 280.0 && vy > 0.0 {
                let boost = if (x < 180.0 && left_up.get_untracked())
                    || (x >= 180.0 && right_up.get_untracked())
                {
                    -9.6
                } else {
                    -vy * 0.65
                };
                vy = boost;
                vx += (x - 180.0) * 0.025;
                play(UiSound::Click);
            }

            if y > 440.0 {
                x = 310.0;
                y = 380.0;
                vx = 0.0;
                vy = 0.0;
            }
            ball.set((x, y, vx, vy));

            // Draw table
            ctx.set_fill_style_str("#14213d");
            ctx.fill_rect(0.0, 0.0, 360.0, 440.0);
            for &(bx, by, r) in BUMPERS {
                ctx.set_fill_style_str("#ff7a1a");
                ctx.begin_path();
                let _ = ctx.arc(bx, by, r, 0.0, std::f64::consts::TAU);
                ctx.fill();
                ctx.set_stroke_style_str("#fff");
                ctx.set_line_width(3.0);
                ctx.stroke();
            }
            // Flippers
            ctx.set_stroke_style_str("#fca311");
            ctx.set_line_width(10.0);
            ctx.set_line_cap("round");
            ctx.begin_path();
            ctx.move_to(85.0, 392.0);
            ctx.line_to(
                165.0,
                if left_up.get_untracked() {
                    370.0
                } else {
                    406.0
                },
            );
            ctx.stroke();
            ctx.begin_path();
            ctx.move_to(275.0, 392.0);
            ctx.line_to(
                195.0,
                if right_up.get_untracked() {
                    370.0
                } else {
                    406.0
                },
            );
            ctx.stroke();
            // Ball
            ctx.set_fill_style_str("#e5e5e5");
            ctx.begin_path();
            let _ = ctx.arc(x, y, 9.0, 0.0, std::f64::consts::TAU);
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
        <div
            class="game-canvas-wrap"
            tabindex="0"
            on:keydown=move |e| match e.key().as_str() {
                "ArrowLeft" | "z" | "a" => left_up.set(true),
                "ArrowRight" | "/" | "d" => right_up.set(true),
                " " => launch(),
                _ => {}
            }
            on:keyup=move |e| match e.key().as_str() {
                "ArrowLeft" | "z" | "a" => left_up.set(false),
                "ArrowRight" | "/" | "d" => right_up.set(false),
                _ => {}
            }
        >
            <div style="display:flex;gap:12px;font-size:12px;">
                <span>{move || format!("Score: {}", score.get())}</span>
                <span>{move || format!("High: {}", best.get())}</span>
                <button class="xp-btn default" type="button" on:click=move |_| launch()>"Launch (Space)"</button>
            </div>
            <canvas node_ref=canvas_ref class="game-canvas" width="360" height="440"></canvas>
            <div class="dpad">
                <button class="xp-btn" type="button" on:pointerdown=move |_| left_up.set(true) on:pointerup=move |_| left_up.set(false)>"← Left Flipper"</button>
                <button class="xp-btn" type="button" on:pointerdown=move |_| right_up.set(true) on:pointerup=move |_| right_up.set(false)>"Right Flipper →"</button>
            </div>
        </div>
    }
}
