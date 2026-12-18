use crate::services::audio::{play, UiSound};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
struct Card {
    suit: u8, // 0=♠ 1=♥ 2=♦ 3=♣
    rank: u8, // 1..=13
    up: bool,
}

impl Card {
    fn is_red(self) -> bool {
        self.suit == 1 || self.suit == 2
    }
    fn label(self) -> String {
        let r = match self.rank {
            1 => "A",
            11 => "J",
            12 => "Q",
            13 => "K",
            n => return format!("{n}{}", suit_char(self.suit)),
        };
        format!("{r}{}", suit_char(self.suit))
    }
}

fn suit_char(s: u8) -> &'static str {
    match s {
        0 => "♠",
        1 => "♥",
        2 => "♦",
        _ => "♣",
    }
}

fn new_deck() -> (Vec<Vec<Card>>, Vec<Card>) {
    let mut deck = Vec::with_capacity(52);
    for suit in 0..4 {
        for rank in 1..=13 {
            deck.push(Card {
                suit,
                rank,
                up: false,
            });
        }
    }
    for i in (1..deck.len()).rev() {
        let j = (js_sys::Math::random() * (i + 1) as f64) as usize;
        deck.swap(i, j);
    }
    let mut tab = vec![Vec::new(); 7];
    for (col, pile) in tab.iter_mut().enumerate() {
        for row in 0..=col {
            if let Some(mut c) = deck.pop() {
                c.up = row == col;
                pile.push(c);
            }
        }
    }
    (tab, deck)
}

#[derive(Clone, Copy, PartialEq)]
enum Sel {
    Waste,
    Tab(usize, usize),
}

#[component]
pub fn SolitaireApp() -> impl IntoView {
    let (init_tab, init_stock) = new_deck();
    let tab = RwSignal::new(init_tab);
    let stock = RwSignal::new(init_stock);
    let waste = RwSignal::new(Vec::<Card>::new());
    let found = RwSignal::new(vec![Vec::<Card>::new(); 4]);
    let sel = RwSignal::new(Option::<Sel>::None);
    let moves = RwSignal::new(0u32);

    let new_game = move || {
        let (t, s) = new_deck();
        tab.set(t);
        stock.set(s);
        waste.set(Vec::new());
        found.set(vec![Vec::new(); 4]);
        sel.set(None);
        moves.set(0);
    };

    let draw_stock = move || {
        sel.set(None);
        let mut s = stock.get_untracked();
        let mut w = waste.get_untracked();
        if let Some(mut c) = s.pop() {
            c.up = true;
            w.push(c);
        } else {
            while let Some(mut c) = w.pop() {
                c.up = false;
                s.push(c);
            }
        }
        stock.set(s);
        waste.set(w);
        moves.update(|m| *m += 1);
        play(UiSound::Click);
    };

    let try_move_to_found = move |fi: usize| {
        let Some(cur_sel) = sel.get_untracked() else {
            return;
        };
        let card = match cur_sel {
            Sel::Waste => waste.get_untracked().last().copied(),
            Sel::Tab(col, idx) => {
                let t = tab.get_untracked();
                if idx + 1 == t[col].len() {
                    t[col].last().copied()
                } else {
                    None
                }
            }
        };
        let Some(c) = card else { return };
        let mut f = found.get_untracked();
        let ok = match f[fi].last() {
            None => c.rank == 1 && c.suit as usize == fi,
            Some(top) => top.suit == c.suit && c.rank == top.rank + 1,
        };
        if ok {
            f[fi].push(c);
            found.set(f);
            match cur_sel {
                Sel::Waste => waste.update(|w| {
                    w.pop();
                }),
                Sel::Tab(col, _) => tab.update(|t| {
                    t[col].pop();
                    if let Some(last) = t[col].last_mut() {
                        last.up = true;
                    }
                }),
            }
            sel.set(None);
            moves.update(|m| *m += 1);
            play(UiSound::Ding);
        }
    };

    let try_move_to_tab = move |dst: usize| {
        let Some(cur_sel) = sel.get_untracked() else {
            return;
        };
        let moving = match cur_sel {
            Sel::Waste => waste
                .get_untracked()
                .last()
                .copied()
                .map(|c| vec![c])
                .unwrap_or_default(),
            Sel::Tab(col, idx) => {
                if col == dst {
                    sel.set(None);
                    return;
                }
                tab.get_untracked()[col][idx..].to_vec()
            }
        };
        let Some(first) = moving.first().copied() else {
            return;
        };
        let mut t = tab.get_untracked();
        let ok = match t[dst].last() {
            None => first.rank == 13,
            Some(top) => top.up && top.is_red() != first.is_red() && top.rank == first.rank + 1,
        };
        if ok {
            t[dst].extend(moving);
            match cur_sel {
                Sel::Waste => waste.update(|w| {
                    w.pop();
                }),
                Sel::Tab(col, idx) => {
                    t[col].truncate(idx);
                    if let Some(last) = t[col].last_mut() {
                        last.up = true;
                    }
                }
            }
            tab.set(t);
            sel.set(None);
            moves.update(|m| *m += 1);
            play(UiSound::Click);
        }
    };

    view! {
        <div class="xp-toolbar">
            <button class="xp-btn" type="button" on:click=move |_| new_game()>"New Deal"</button>
            <span style="margin-left:auto;font-size:11px;">{move || format!("Moves: {}", moves.get())}</span>
        </div>
        <div class="sol-board">
            <div class="sol-top">
                <div class="sol-row">
                    <button class="sol-slot" type="button" on:click=move |_| draw_stock()>
                        {move || if stock.get().is_empty() { "↺" } else { "🂠" }}
                    </button>
                    {move || match waste.get().last().copied() {
                        Some(c) => view! {
                            <button
                                class=move || format!("sol-card {} {}", if c.is_red() { "red" } else { "" }, if sel.get() == Some(Sel::Waste) { "sel" } else { "" })
                                type="button"
                                on:click=move |_| sel.set(Some(Sel::Waste))
                            ><span>{c.label()}</span><span style="align-self:flex-end;">{suit_char(c.suit)}</span></button>
                        }.into_any(),
                        None => view! { <div class="sol-slot"></div> }.into_any(),
                    }}
                </div>
                <div class="sol-row">
                    {(0..4).map(|fi| view! {
                        <button class="sol-slot" type="button" on:click=move |_| try_move_to_found(fi)>
                            {move || found.get()[fi].last().map(|c| c.label()).unwrap_or_else(|| suit_char(fi as u8).to_string())}
                        </button>
                    }).collect_view()}
                </div>
            </div>
            <div class="sol-tab">
                {(0..7).map(|col| view! {
                    <div class="sol-col" on:click=move |_| { if tab.get()[col].is_empty() { try_move_to_tab(col); } }>
                        {move || tab.get()[col].iter().enumerate().map(|(idx, c)| {
                            let card = *c;
                            let top_px = idx * 20;
                            let is_sel = sel.get() == Some(Sel::Tab(col, idx));
                            let cls = if !card.up {
                                "sol-card back".to_string()
                            } else {
                                format!("sol-card {} {}", if card.is_red() { "red" } else { "" }, if is_sel { "sel" } else { "" })
                            };
                            view! {
                                <button
                                    class=cls
                                    style=format!("top:{top_px}px;")
                                    type="button"
                                    on:click=move |e| {
                                        e.stop_propagation();
                                        if !card.up { return; }
                                        if sel.get().is_some() && sel.get() != Some(Sel::Tab(col, idx)) {
                                            try_move_to_tab(col);
                                        } else {
                                            sel.set(Some(Sel::Tab(col, idx)));
                                        }
                                    }
                                >
                                    {if card.up { card.label() } else { String::new() }}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}
