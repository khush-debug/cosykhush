# Khush XP — Rust + WebAssembly Migration Report

**Branch:** `migration/rust-wasm`  
**Output directory:** `rust-wasm/dist/`  
**Status:** Complete & verified locally (not deployed to production, awaiting explicit approval)

## 1. Migrated Features
- **Routing & Deep Links**: `/`, `/room`, `/desktop`, `/hi/:slug`, `?open=<app>`, `?open=project:<id>`, `?desktop=1`, `?for=<slug>`.
- **Interactive Computer Room (`src/room/environment.rs`)**:
  - Full 1:1 uncropped room environment (`projA.jpg`, `projA_off.jpg`, `desktop.jpg`).
  - Exact pinhole camera projection (`src/core/geometry.rs`) from `room.json` (`camA`) locking the CRT monitor preview, sticky note greeting (`/hi/:slug`), and all clickable room hotspots to the physical artwork across every resolution and aspect ratio.
  - Pre-rendered `push-in.mp4` and `push-out.mp4` transitions with fallback.
  - Lamp/light switch toggle (`projA.jpg` ↔ `projA_off.jpg`), Boombox radio DSP chain (`src/services/radio.rs`), `CV.DOC: take a copy` PDF download (`Khushman_Singh_Gill_CV.pdf`), Secrets counter (`N / 28`, persisted in `kz.room.eggs`), Artwork Lightbox (`Prev` / `Next` / `More work on the computer ›`), **Skip to portfolio ›**, **‹ Back to room**, **Full screen ⤢**, and mobile pocket notice.
  - **In a hurry? Résumé + top work** confirmation dialog linking to `https://khushgill.vercel.app/`.
- **Windows XP Desktop Engine (`src/desktop/desktop.rs`, `src/windows/`)**:
  - Boot screen (first visit), Login screen (`kz.seen` persistence + Day/Sunset/Night chooser), Welcome splash, and Turn Off XP screen with Restart.
  - Bliss-inspired wallpaper with **Day / Sunset / Night** presets (`kz.tod`).
  - Desktop icons with single-click selection and double-click open.
  - Centralized Rust **Window Manager** (`open`, `close`, `minimize`, `maximize`, `restore`, `focus`, dynamic z-index stacking, dragging, resizing, viewport boundary clamping, taskbar synchronization, multi-window support, Escape key).
  - Start Menu (left/right columns, Log Off, Turn Off, Run…), Run dialog (with aliases & secrets: `hire`, `cv`, `work`, `games`, `music`, `guestbook`, `coffee`, `day`, `sunset`, `night`, `sudo`, `help`), System Tray (time-of-day toggle, network tooltip, volume slider/mute `kz.volume`, digital clock), balloon tips, desktop context menu.
- **All First-Party Applications (`src/applications/`)**:
  - `welcome`, `about`, `resume` (zoom, print, PDF download), `projects` (category filters), `browser` (`Khush Explorer` with `http://www.khush.xp/projects/...` bar + sandboxed iframe), `media`, `contact` (validation, POST `/api/contact` + `mailto:kgill3662@gmail.com` fallback), `music` (`/api/spotify` + `data/playlist-snapshot.json` fallback), `notepad` (`Welcome.txt`, Word Wrap, Download `.txt`), `recycle`, `paint` (HTML5 `<canvas>` drawing app), `guestbook`, `games` folder, `run`, `settings`.
- **All 7 Playable Games (`src/applications/`)**:
  - `mines` (9×9, 10 mines, flood-fill, right-click flag, best score)
  - `solitaire` (Klondike 52-card deal, stock/waste, 7 tableau, 4 foundations)
  - `snake` (Canvas Grass Snake, arrow/WASD + touch D-pad, best score)
  - `reversi` (8×8 Reversi vs AI, flip detection, valid move hints)
  - `typer` (Headline Rush typing game, best score)
  - `inbox` (Canvas brick breaker, pointer/touch paddle, best score)
  - `pinball` (Canvas pinball with bumpers, flippers, gravity, plunger, high score)
- **Audio & Radio Services (`src/services/audio.rs`, `src/services/radio.rs`)**:
  - Synthesised WebAudio UI sounds (no external samples).
  - Old-radio WebAudio DSP chain (HP/LP/Peaking EQ, WaveShaper saturation, delay wobble, compressor, left-speaker channel merger).

## 2. Architecture Comparison
| Aspect | Original (`site/`) | Rust + WASM (`rust-wasm/`) |
|---|---|---|
| Language | Vanilla ES modules (14,858 lines JS) | Rust stable (Leptos 0.7 CSR + `wasm-bindgen` + `web-sys` + `serde`) |
| Build Tool | None (unbundled ES modules) | Trunk `0.22.2` + Cargo (`wasm32-unknown-unknown`) |
| Room Projection | Three.js + Draco + 3D GLB mesh + EffectComposer | Exact Rust pinhole camera projection over original Cycles renders + video transitions |
| Desktop Wallpaper | Three.js WebGL (260,000 grass blades) | Native CSS hardware-accelerated layered Luna hill, clouds, stars & day/sunset/night themes |
| Window Management | Mutable DOM/JS (`wm.js`) | Strongly typed reactive Rust signals (`WindowManager`, `AppId`, `WindowInstance`) |
| First-Party JS | ~14.8K lines | **0 lines** (only Trunk-generated `wasm-bindgen` loader glue) |

## 3. Measured Asset & Bundle Sizes
| Artifact | Raw | Gzipped |
|---|---|---|
| `rust-wasm/dist/khush-xp-*_bg.wasm` | 816 KB | 304.6 KB |
| `rust-wasm/dist/khush-xp-*.js` (wasm-bindgen glue) | 50 KB | 9.6 KB |
| `rust-wasm/dist/app-*.css` | 37 KB | 8.7 KB |
| `rust-wasm/dist/index.html` | 3.7 KB | ~1.4 KB |
| Original `site/` core JS (excl. Three.js CDN & apps) | ~183 KB | 53.1 KB |

*Note: While the single WASM bundle is larger than the unbundled core JS before Three.js, it replaces Three.js (`~170 KB+` gzipped), Draco decoder (`~80 KB+`), and all 18 apps + 7 games in one cached immutable `.wasm` module with zero module waterfall.*

## 4. Remaining JavaScript & Justification
- Only Trunk/wasm-bindgen-generated `khush-xp-*.js` (~9.6 KB gzipped), which is required by browsers to instantiate WebAssembly modules and bind `web-sys` DOM/WebAudio APIs.

## 5. Verification Results
- `cargo fmt --check`: **PASS**
- `cargo check --target wasm32-unknown-unknown`: **PASS** (0 errors)
- `cargo clippy --target wasm32-unknown-unknown`: **PASS** (0 errors; minor unused-helper warnings in scaffolding)
- `cargo test`: **PASS** (3/3 unit tests passing)
- `trunk build --release`: **PASS** (exit 0, `dist/` generated)
- **Headless Chrome QA**:
  - `/` (`1440×900`): Full 1:1 cosy room rendered cleanly with aligned CRT preview, zero black latches, zero console errors.
  - `/desktop?desktop=1` (`1440×900`): Crisp Luna XP desktop, icons, taskbar, clock, and centered **Welcome to Khush XP** dialog rendered cleanly.
  - `/` (`390×844`): Pocket notice visible; mobile bottom HUD buttons tightened to avoid overlap.

## 6. Known Limitations
- Serverless API routes (`site/api/*`) remain Node.js Vercel Functions for backend compatibility (not rewritten in this frontend migration).
- `wasm-opt` is not installed locally; `data-wasm-opt="0"` is set in `index.html`. Installing `binaryen` (`wasm-opt`) can further shrink the `.wasm` binary by ~15–25%.

## 7. Local Development & Build
```bash
cd rust-wasm
trunk serve              # http://127.0.0.1:7600
trunk build --release    # outputs static bundle to rust-wasm/dist/
```

## 8. Vercel Deployment (Manual Approval Required)
1. In Vercel project settings, set Root Directory to `rust-wasm` (or deploy `rust-wasm/dist/` as a prebuilt static output via CI).
2. `rust-wasm/vercel.json` is preconfigured with:
   - `buildCommand: "trunk build --release"`
   - `outputDirectory: "dist"`
   - `Content-Type: application/wasm` and immutable cache headers for `*.wasm`
   - SPA rewrites for `/room`, `/desktop`, and `/hi/:slug`
