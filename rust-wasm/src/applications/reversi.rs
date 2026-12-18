use crate::services::audio::{play, UiSound};
use leptos::prelude::*;

const DIRS: &[(i32, i32)] = &[
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

fn init_board() -> [i8; 64] {
    let mut b = [0i8; 64];
    b[3 * 8 + 3] = 2; // white
    b[3 * 8 + 4] = 1; // black
    b[4 * 8 + 3] = 1;
    b[4 * 8 + 4] = 2;
    b
}

fn flips(b: &[i8; 64], idx: usize, player: i8) -> Vec<usize> {
    if b[idx] != 0 {
        return Vec::new();
    }
    let opp = if player == 1 { 2 } else { 1 };
    let x0 = (idx % 8) as i32;
    let y0 = (idx / 8) as i32;
    let mut total = Vec::new();
    for &(dx, dy) in DIRS {
        let mut x = x0 + dx;
        let mut y = y0 + dy;
        let mut line = Vec::new();
        while (0..8).contains(&x) && (0..8).contains(&y) {
            let ni = y as usize * 8 + x as usize;
            if b[ni] == opp {
                line.push(ni);
            } else if b[ni] == player {
                if !line.is_empty() {
                    total.extend(line);
                }
                break;
            } else {
                break;
            }
            x += dx;
            y += dy;
        }
    }
    total
}

#[component]
pub fn ReversiApp() -> impl IntoView {
    let board = RwSignal::new(init_board());
    let status = RwSignal::new("Your turn (Black)".to_string());

    let counts = move || {
        let b = board.get();
        let black = b.iter().filter(|&&c| c == 1).count();
        let white = b.iter().filter(|&&c| c == 2).count();
        (black, white)
    };

    let play_move = move |idx: usize| {
        let mut b = board.get_untracked();
        let f = flips(&b, idx, 1);
        if f.is_empty() {
            return;
        }
        b[idx] = 1;
        for i in f {
            b[i] = 1;
        }
        play(UiSound::Click);

        // Simple greedy AI response for White
        let best_ai = (0..64)
            .map(|i| (i, flips(&b, i, 2)))
            .filter(|(_, fl)| !fl.is_empty())
            .max_by_key(|(_, fl)| fl.len());
        if let Some((ai_idx, ai_fl)) = best_ai {
            b[ai_idx] = 2;
            for i in ai_fl {
                b[i] = 2;
            }
        }
        board.set(b);
        let any_black = (0..64).any(|i| !flips(&b, i, 1).is_empty());
        if !any_black {
            let bl = b.iter().filter(|&&c| c == 1).count();
            let wh = b.iter().filter(|&&c| c == 2).count();
            status.set(if bl >= wh {
                format!("You win {bl}–{wh}!")
            } else {
                format!("AI wins {wh}–{bl}")
            });
        } else {
            status.set("Your turn (Black)".into());
        }
    };

    view! {
        <div class="app-pad" style="display:flex;flex-direction:column;align-items:center;gap:10px;background:#ece9d8;">
            <div style="display:flex;align-items:center;gap:12px;font-size:12px;">
                <strong>{move || { let (bl, wh) = counts(); format!("⚫ {bl}  ·  ⚪ {wh}") }}</strong>
                <span>{move || status.get()}</span>
                <button class="xp-btn" type="button" on:click=move |_| { board.set(init_board()); status.set("Your turn (Black)".into()); }>"New Game"</button>
            </div>
            <div class="rev-board">
                {move || {
                    let b = board.get();
                    (0..64).map(|i| {
                        let valid = !flips(&b, i, 1).is_empty();
                        view! {
                            <button class="rev-cell" type="button" on:click=move |_| play_move(i)>
                                {match b[i] {
                                    1 => view! { <span class="rev-disc black"></span> }.into_any(),
                                    2 => view! { <span class="rev-disc white"></span> }.into_any(),
                                    _ if valid => view! { <span class="rev-hint"></span> }.into_any(),
                                    _ => view! { <span></span> }.into_any(),
                                }}
                            </button>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}
