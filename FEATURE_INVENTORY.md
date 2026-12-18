# Khush XP — Feature Inventory

## Routes & Deep Links
- `/` — Interactive 3D-style cosy computer room
- `/room` — Same room experience
- `/desktop` — Standalone Windows XP desktop environment
- `/hi/:slug` — Personalized greeting note on monitor glass (`/api/link?s=<slug>`)
- `/?open=<app>` / `/desktop?open=<app>` — Opens specific app directly
- `/?open=project:<id>` — Opens project in Khush Explorer / Media Player
- `/?desktop=1` — Skips boot/login directly to desktop

## Interactive Computer Room
- Full 1:1 uncropped cosy room render (`projA.jpg`, `projA_off.jpg`, `desktop.jpg`)
- Mathematically projected CRT preview & all clickable hotspots from `room.json`
- Pre-rendered `push-in.mp4` and `push-out.mp4` transitions
- Lamp toggle, Boombox WebAudio DSP radio, `CV.DOC` PDF download, sticky notes, artwork lightbox (Prev/Next/More work), 28 secrets counter (`kz.room.eggs`), **Skip to portfolio ›**, **‹ Back to room**, **Full screen ⤢**, **In a hurry? Résumé + top work** confirmation dialog (`https://khushgill.vercel.app/`), mobile pocket notice

## Windows XP Desktop Engine
- Boot, Login (`kz.seen` + Day/Sunset/Night chooser), Welcome splash, Turn Off XP screen
- Bliss-inspired wallpaper (Day / Sunset / Night)
- Desktop icons: My Resume, My Projects, My Music, About Me, Contact Me, Games, Recycle Bin
- Centralized Rust Window Manager (open/close/min/max/restore/drag/resize/focus/z-index/taskbar sync/boundary clamping/Escape)
- Start Menu, Run box (aliases & secrets), System Tray (time-of-day, network, volume/mute `kz.volume`, clock), balloon tips, context menu

## First-Party Applications (18 + Games Folder)
- About Me, My Resume, My Projects, Khush Explorer, Media Player, Contact Me, My Music, Notepad, Recycle Bin, Paint, Guestbook, Games Folder, Run, Display Properties
- 7 playable games: Mines, Solitaire, Grass Snake, Reversi, Headline Rush, Inbox Zero, Pinball

## Persistence Keys (`localStorage`)
- `kz.seen`, `kz.welcome`, `kz.volume`, `kz.tod`, `kz.room.eggs`
- `khush-mines-best`, `khush-snake-best`, `khush-typer-best`, `khush-inbox-best`, `khush-pinball-hi`
