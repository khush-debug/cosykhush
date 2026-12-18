use crate::core::storage::{get_u32, set_u32_max, KEY_MINES_BEST};
use crate::services::audio::{play, UiSound};
use leptos::prelude::*;

const W: usize = 9;
const H: usize = 9;
const MINES: usize = 10;

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    mine: bool,
    open: bool,
    flag: bool,
    adj: u8,
}

fn build_board() -> Vec<Cell> {
    let mut cells = vec![
        Cell {
            mine: false,
            open: false,
            flag: false,
            adj: 0
        };
        W * H
    ];
    let mut placed = 0;
    while placed < MINES {
        let idx = (js_sys::Math::random() * (W * H) as f64) as usize;
        if idx < W * H && !cells[idx].mine {
            cells[idx].mine = true;
            placed += 1;
        }
    }
    for y in 0..H {
        for x in 0..W {
            if cells[y * W + x].mine {
                continue;
            }
            let mut n = 0;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0
                        && ny >= 0
                        && nx < W as i32
                        && ny < H as i32
                        && cells[ny as usize * W + nx as usize].mine
                    {
                        n += 1;
                    }
                }
            }
            cells[y * W + x].adj = n;
        }
    }
    cells
}

#[component]
pub fn MinesApp() -> impl IntoView {
    let board = RwSignal::new(build_board());
    let game_state = RwSignal::new("playing"); // playing | won | lost
    let moves = RwSignal::new(0u32);
    let best = RwSignal::new(get_u32(KEY_MINES_BEST));

    let reset = move || {
        board.set(build_board());
        game_state.set("playing");
        moves.set(0);
    };

    let reveal = move |idx: usize| {
        if game_state.get_untracked() != "playing" {
            return;
        }
        let mut cells = board.get_untracked();
        if cells[idx].open || cells[idx].flag {
            return;
        }
        moves.update(|m| *m += 1);
        if cells[idx].mine {
            for c in &mut cells {
                if c.mine {
                    c.open = true;
                }
            }
            board.set(cells);
            game_state.set("lost");
            play(UiSound::Error);
            return;
        }
        // Iterative flood-fill
        let mut stack = vec![idx];
        while let Some(cur) = stack.pop() {
            if cells[cur].open || cells[cur].flag {
                continue;
            }
            cells[cur].open = true;
            if cells[cur].adj == 0 {
                let x = (cur % W) as i32;
                let y = (cur / W) as i32;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let nx = x + dx;
                        let ny = y + dy;
                        if nx >= 0 && ny >= 0 && nx < W as i32 && ny < H as i32 {
                            let ni = ny as usize * W + nx as usize;
                            if !cells[ni].open && !cells[ni].mine {
                                stack.push(ni);
                            }
                        }
                    }
                }
            }
        }
        let won = cells.iter().all(|c| c.mine || c.open);
        board.set(cells);
        if won {
            game_state.set("won");
            play(UiSound::Ding);
            best.set(set_u32_max(
                KEY_MINES_BEST,
                100u32.saturating_sub(moves.get_untracked()),
            ));
        } else {
            play(UiSound::Click);
        }
    };

    let toggle_flag = move |e: web_sys::MouseEvent, idx: usize| {
        e.prevent_default();
        if game_state.get_untracked() != "playing" {
            return;
        }
        board.update(|cells| {
            if !cells[idx].open {
                cells[idx].flag = !cells[idx].flag;
            }
        });
    };

    let flags_left = move || {
        let used = board.get().iter().filter(|c| c.flag).count() as i32;
        MINES as i32 - used
    };

    view! {
        <div class="mines-wrap">
            <div class="mines-hud">
                <span class="mines-led">{move || format!("{:02}", flags_left().max(0))}</span>
                <button class="xp-btn" type="button" on:click=move |_| reset()>
                    {move || match game_state.get() { "won" => "😎", "lost" => "😵", _ => "🙂" }}
                </button>
                <span class="mines-led">{move || format!("{:02}", moves.get().min(99))}</span>
            </div>
            <div class="mines-grid" style=format!("grid-template-columns:repeat({W},24px);")>
                {move || board.get().into_iter().enumerate().map(|(i, c)| {
                    let cls = if c.open && c.mine { "mine-cell open boom" } else if c.open { "mine-cell open" } else { "mine-cell" };
                    let txt = if c.open {
                        if c.mine { "💣".to_string() } else if c.adj > 0 { c.adj.to_string() } else { String::new() }
                    } else if c.flag { "🚩".to_string() } else { String::new() };
                    let col = match c.adj {
                        1 => "#0000ff", 2 => "#008000", 3 => "#ff0000", 4 => "#000080",
                        5 => "#800000", 6 => "#008080", _ => "#000000",
                    };
                    view! {
                        <button
                            class=cls
                            style=format!("color:{col};")
                            type="button"
                            on:click=move |_| reveal(i)
                            on:contextmenu=move |e| toggle_flag(e, i)
                        >{txt}</button>
                    }
                }).collect_view()}
            </div>
            <div style="font-size:11px;color:#333;">
                {move || format!("Left-click reveal · Right-click flag · Best: {}", best.get())}
            </div>
        </div>
    }
}
