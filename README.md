# ASCII Doom (`ascii-doom-rs`)

A procedural first-person 2.5D raycasting game built in **Rust**, **Ratatui**, and **Ratzilla**, compiled to **WebAssembly** for desktop and mobile browsers. Every wall, door, enemy, weapon, pickup, and HUD element is rendered procedurally in ASCII/Unicode cells with RGB colors—zero external art or audio assets.

**Live Demo:** <https://ascii-doom-seven.vercel.app/>

## Features

- **20 Procedural Sectors:** Each run generates randomized `24×24` levels (`Sector 01`–`20`) with BFS-verified solvable paths, brick walls, pulsing toxic tech walls, sliding blue steel doors, and a glowing yellow Exit portal.
- **DDA Raycaster:** Perpendicular wall distance, per-column Z-buffer occlusion, solid-background wall shading, wall-base ambient occlusion, floor reflections, ceiling/floor gradients, and portrait-aware aspect scaling on mobile.
- **Armed Enemy Troopers:** Camouflage-clad troopers with multi-tier distance scaling, walking stride animation, line-of-sight ranged firing, instant close-quarters melee stab, muzzle/hit flashes, and 3-second corpse persistence before blinking out, scaling from **2** hostiles in Sector 01 up to **21** in Sector 20.
- **Animated Props & Combat:** Solid gunmetal/walnut shotgun with walk bobbing, fiery muzzle blast, muzzle-flash world lighting, hit-marker crosshair, sliding steel doors, pulsing toxic walls, and translucent glass `ʜᴇᴀʟᴛʜ` / `ᴀᴍᴍᴏ` pickups.
- **Desktop & Mobile Ready:** Classic colored **DOOM** ASCII art title screen, Ratzilla `CanvasBackend` full-viewport rendering, centered `1:1` local radar minimap, top-left `INTEL / CONTROLS` legend, responsive status bar, and automatic touch controls on mobile devices.

## Controls

| Input | Action |
| --- | --- |
| `W` / `↑` | Move forward |
| `S` / `↓` | Move backward |
| `A` / `D` | Strafe left / right |
| `←` / `→` | Turn left / right |
| `Space` | Fire shotgun (hitscan) |
| `E` | Open nearby blue steel door / engage exit |
| `Enter` | Start from Title Screen |
| `R` | Instant restart |

On touchscreens/mobile devices, an on-screen D-pad and `USE` / `FIRE` / `START` / `RST` buttons appear automatically.

## Run Locally

Install Rust with the `wasm32-unknown-unknown` target and `trunk`, then run:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve
```

Open <http://127.0.0.1:8080/> in your browser.

### Checks & Release Build

```sh
cargo check --target wasm32-unknown-unknown
cargo test
trunk build --release
```

`trunk build --release` outputs the static site and `.wasm` bundle to `dist/`.

## Architecture

- `src/map.rs` — Procedural `24×24` level generator, BFS solvability check, tile collision queries, and sliding door animations.
- `src/player.rs` — Camera vectors (`FOV_PLANE = 0.66`), rotation, and axis-separated bounding-box wall sliding collision.
- `src/raycaster.rs` — DDA raycasting, per-column Z-buffer, animated steel doors, toxic/exit shaders, and ceiling/floor gradients.
- `src/sprites.rs` — Troopers (ranged AI, camo textures, hit flash, 3-stage death animation) and animated Health/Ammo pickups.
- `src/weapon.rs` — Shotgun viewmodel, walk bob, multi-stage muzzle flash, hit-marker crosshair, and hitscan detection.
- `src/hud.rs` — Top-left `INTEL / CONTROLS` panel, top-right centered `1:1` radar minimap, and responsive bottom status bar.
- `src/game.rs` — Game state machine (`Title`, `Playing`, `GameOver`, `Complete`), 5-level progression, toxic proximity hazard, and overlays.
- `src/main.rs` — Ratzilla `CanvasBackend` event/render loop with `blur` stuck-key protection.

## Deploy to Vercel

The included `vercel.json` and `vercel-build.sh` install the minimal Rust toolchain, `wasm32-unknown-unknown` target, and `trunk` during the Vercel build, then publish `dist/`:

1. Push this repository to GitHub.
2. Import it in Vercel (keeps `bash ./vercel-build.sh` and `dist` automatically).
3. Deploy—no backend or environment variables required.

## License

MIT
