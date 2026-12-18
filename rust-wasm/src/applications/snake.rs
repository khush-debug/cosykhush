use crate::core::storage::{get_u32, set_u32_max, KEY_SNAKE_BEST};
use crate::services::audio::{play, UiSound};
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const COLS: i32 = 18;
const ROWS: i32 = 16;
const CELL: f64 = 20.0;

#[component]
pub fn SnakeApp() -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let snake = RwSignal::new(vec![(9, 8), (8, 8), (7, 8)]);
    let dir = RwSignal::new((1i32, 0i32));
    let food = RwSignal::new((14i32, 8i32));
    let score = RwSignal::new(0u32);
    let best = RwSignal::new(get_u32(KEY_SNAKE_BEST));
    let alive = RwSignal::new(true);

    let reset = move || {
        snake.set(vec![(9, 8), (8, 8), (7, 8)]);
        dir.set((1, 0));
        food.set((14, 8));
        score.set(0);
        alive.set(true);
    };

    let draw = move || {
        let Some(c_el) = canvas_ref.get() else { return };
        let c: HtmlCanvasElement = c_el.into();
        let Ok(Some(ctx_obj)) = c.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };

        // Grass checkerboard background
        for y in 0..ROWS {
            for x in 0..COLS {
                ctx.set_fill_style_str(if (x + y) % 2 == 0 {
                    "#4a9f22"
                } else {
                    "#42911d"
                });
                ctx.fill_rect(x as f64 * CELL, y as f64 * CELL, CELL, CELL);
            }
        }
        // Food
        let (fx, fy) = food.get_untracked();
        ctx.set_fill_style_str("#e53935");
        ctx.fill_rect(
            fx as f64 * CELL + 2.0,
            fy as f64 * CELL + 2.0,
            CELL - 4.0,
            CELL - 4.0,
        );
        // Snake
        for (i, &(sx, sy)) in snake.get_untracked().iter().enumerate() {
            ctx.set_fill_style_str(if i == 0 { "#ffd23a" } else { "#1b5e20" });
            ctx.fill_rect(
                sx as f64 * CELL + 1.0,
                sy as f64 * CELL + 1.0,
                CELL - 2.0,
                CELL - 2.0,
            );
        }
    };

    Effect::new(move |_| {
        draw();
        let cb = Closure::<dyn Fn()>::new(move || {
            if !alive.get_untracked() {
                draw();
                return;
            }
            let (dx, dy) = dir.get_untracked();
            let mut body = snake.get_untracked();
            let (hx, hy) = body[0];
            let next = (hx + dx, hy + dy);
            if next.0 < 0 || next.1 < 0 || next.0 >= COLS || next.1 >= ROWS || body.contains(&next)
            {
                alive.set(false);
                play(UiSound::Error);
                return;
            }
            body.insert(0, next);
            if next == food.get_untracked() {
                let s = score.get_untracked() + 1;
                score.set(s);
                best.set(set_u32_max(KEY_SNAKE_BEST, s));
                play(UiSound::Ding);
                let nx = (js_sys::Math::random() * COLS as f64) as i32;
                let ny = (js_sys::Math::random() * ROWS as f64) as i32;
                food.set((nx, ny));
            } else {
                body.pop();
            }
            snake.set(body);
            draw();
        });
        let id = web_sys::window().and_then(|w| {
            w.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                140,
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

    let set_dir = move |nx: i32, ny: i32| {
        let (cx, cy) = dir.get_untracked();
        if cx != -nx || cy != -ny {
            dir.set((nx, ny));
        }
    };

    view! {
        <div
            class="game-canvas-wrap"
            tabindex="0"
            on:keydown=move |e| match e.key().as_str() {
                "ArrowUp" | "w" => set_dir(0, -1),
                "ArrowDown" | "s" => set_dir(0, 1),
                "ArrowLeft" | "a" => set_dir(-1, 0),
                "ArrowRight" | "d" => set_dir(1, 0),
                _ => {}
            }
        >
            <div style="display:flex;gap:14px;font-size:12px;">
                <span>{move || format!("Score: {}", score.get())}</span>
                <span>{move || format!("Best: {}", best.get())}</span>
                <button class="xp-btn" type="button" on:click=move |_| reset()>{move || if alive.get() { "Restart" } else { "Play Again" }}</button>
            </div>
            <canvas node_ref=canvas_ref class="game-canvas" width=(COLS as f64 * CELL) as u32 height=(ROWS as f64 * CELL) as u32></canvas>
            <div class="dpad">
                <button class="xp-btn" type="button" on:click=move |_| set_dir(-1, 0)>"←"</button>
                <button class="xp-btn" type="button" on:click=move |_| set_dir(0, -1)>"↑"</button>
                <button class="xp-btn" type="button" on:click=move |_| set_dir(0, 1)>"↓"</button>
                <button class="xp-btn" type="button" on:click=move |_| set_dir(1, 0)>"→"</button>
            </div>
        </div>
    }
}
