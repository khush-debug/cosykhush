# Khush XP — Feature Inventory

## Routes & Deep Links
- `/` — Interactive 3D-style cosy computer room
- `/room` — Same room experience
- `/desktop` — Standalone Windows XP desktop environment
- `/hi/:slug` — Personalized greeting note on monitor glass (fetches `/api/link?s=<slug>`)
- `/?open=<app>` or `/desktop?open=<app>` — Opens specific app directly
- `/?open=project:<id>` — Opens project in Khush Explorer / Media Player
- `/?desktop=1` — Skips boot/login directly to desktop
- `/?open=music&shuffle=1` — Opens My Music shuffled

## Interactive Computer Room Features
- Full 1:1 cosy room render (`projA.jpg` / `projA_off.jpg` / `poster.jpg`) with contain-fit framing
- Pre-rendered push-in (`push-in.mp4`) and push-out (`push-out.mp4`) transitions with smooth CSS fallback
- CRT monitor glass mathematically projected via `room.json` pinhole camera (`camA`)
- Embedded interactive XP desktop aligned to the physical monitor glass
- Clickable room hotspots (28 secrets tracked in `localStorage` / counter `Secrets found: N / 28`):
  - Computer monitor (power on / enter desktop)
  - Boombox radio (WebAudio DSP old-radio filter chain + left speaker)
  - Desk lamp & wall light switch (toggles `projA.jpg` ↔ `projA_off.jpg`)
  - Lanyard (opens My Resume)
  - Camera (opens My Projects)
  - Rubik's cube (opens Games)
  - Headphones (opens My Music)
  - Floppy disk `CV.DOC: take a copy` (downloads `Khushman_Singh_Gill_CV.pdf`)
  - Sticky notes (`hire me :)`, `call mum`, dynamic `/hi/:slug` greeting)
  - 3 wall posters + 5 drawings (artwork lightbox with Prev/Next/More work)
  - Interactive props: teddy bear, trophy, globe, robot, alarm clock, mug, plant, succulent, toybox, backpack, toy cars, magazines, floppies
- Controls: **Skip to portfolio ›**, **‹ Back to room**, **Full screen ⤢**, **In a hurry? Résumé + top work** (confirmation dialog linking to `https://khushgill.vercel.app/`)
- Mobile orientation / pocket notice

## Windows XP Desktop Engine
- Boot screen (first visit, skippable)
- Login screen (returning visitors, `kz.seen` persistence, Time of Day chooser)
- Welcome splash screen & Turn Off XP screen with Restart button
- Voxel Luna wallpaper with Day / Sunset / Night themes
- Desktop icons: My Resume, My Projects, My Music, About Me, Contact Me, Games, Recycle Bin
  - Single-click select, double-click open (single-tap on touch), keyboard navigation
- Centralized Window Manager:
  - Open, close, minimize, maximize, restore
  - Dragging & resizing with viewport boundary clamping
  - Dynamic z-index focus stacking, active/inactive styling
  - Taskbar button synchronization & toggle minimize/restore
  - Multi-window support, Escape / Alt+F4 keyboard support
- Start menu (left & right columns, Log Off, Turn Off, Run box)
- Run box aliases/secrets (`hire`, `cv`, `work`, `games`, `music`, `guestbook`, `coffee`, `night`, `sunset`, `day`, `time`, `sudo`, `help`)
- System tray: Time-of-day switcher, network status tooltip, volume slider & mute toggle (`kz.volume`), digital clock
- Welcome to Khush XP dialog (`kz.welcome` startup preference)
- Display Properties (Time of Day + visual effects)
- Balloon tips & context menus

## First-Party Applications (18 + Games Folder)
1. **About Me** — Khushman Singh Gill bio, stats, highlights, skill chips, external links
2. **My Resume** — Full structured CV, zoom, print, download `Khushman_Singh_Gill_CV.pdf`
3. **My Projects** — Explorer view with category filters, `/api/site` + `data/site.json` fallback
4. **Khush Explorer** (`browser`) — Period browser (`http://www.khush.xp/projects/...`), history back/forward/home/refresh, sandboxed iframe
5. **Media Player** (`media`) — Video/image viewer
6. **Contact Me** (`contact`) — Mail compose form, validation, POST `/api/contact` + `mailto:kgill3662@gmail.com` fallback
7. **My Music** (`music`) — Playlist player (`data/playlist-snapshot.json` + `/api/spotify`), shuffle/prev/next, Spotify embed
8. **Notepad** (`notepad`) — Plain text editor with `Welcome.txt`, Word Wrap, Download `.txt`
9. **Recycle Bin** (`recycle`) — Drafts bin with restore/empty
10. **Paint** (`paint`) — HTML5 `<canvas>` drawing app (brush, eraser, line, rect, palette, sizes, clear, PNG export)
11. **Guestbook** (`guestbook`) — Reads/posts `/api/guestbook` with local fallback
12. **Games Folder** — Launcher for all 7 playable games
13. **Mines** (`mines`) — Minesweeper (Easy/Medium/Hard, flags, flood-fill, timer, `khush-mines-best`)
14. **Solitaire** (`solitaire`) — Klondike solitaire (stock/waste, 7 tableau, 4 foundations, undo, stats)
15. **Grass Snake** (`snake`) — Canvas Snake game (keyboard + touch, speeds, `khush-snake-best`)
16. **Reversi** (`reversi`) — 8×8 Reversi vs AI (valid hints, flips, score, `khush-reversi-stats`)
17. **Headline Rush** (`typer`) — Typing speed/accuracy game (`khush-typer-best`)
18. **Inbox Zero** (`inbox`) — Canvas paddle-and-ball brick breaker (`khush-inbox-best`)
19. **Pinball** (`pinball`) — Canvas pinball with flippers, plunger, bumpers (`khush-pinball-hi`)

## Persistence Keys (`localStorage`)
- `kz.seen` — first-visit boot vs returning login
- `kz.welcome` — show Welcome dialog on startup
- `kz.volume` — `{ v: number, m: boolean }` audio volume & mute
- `kz.tod` — `day` | `sunset` | `night`
- `kz.room.eggs` — discovered room secrets list
- `khush-mines-best`, `khush-solitaire-stats`, `khush-snake-best`, `khush-reversi-stats`, `khush-typer-best`, `khush-inbox-best`, `khush-pinball-hi`

## Backend Endpoints (Preserved as-is)
- `GET /api/site`
- `POST /api/contact`
- `GET /api/guestbook`, `POST /api/guestbook`
- `GET /api/spotify`
- `GET /api/link?s=<slug>`
- `POST /api/hit`
