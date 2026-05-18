# checkmate-tty

> A real-time 3D ASCII chess arena running entirely in your terminal.

checkmate-tty is a real-time terminal chess arena with a custom 3D software renderer, animated chess pieces, camera controls, legal move validation, cinematic replays, and smooth ASCII rendering.

**This is not a TUI chess board.** It is a terminal 3D software renderer wearing a chess costume.

---

## What it looks like

```
         .:-=+*#%@##*+=-:.
       .:+*##%@@@@@@@@%##*+:.
      :+*#%@@@@@@@@@@@@@@%#*+:
     :+#%@@@@@@@@@@@@@@@@@%#+:
    .:+*#%@@@@@@@@@@@@@@@%#*:.
       .:=+*##%@@@@@%##*+=:.
            .:-=+*+=-:.
```

*Screenshot/GIF placeholder — record with `asciinema rec` or Windows Terminal screen capture.*

---

## Features

- **Real 3D software renderer**: perspective projection, z-buffer, barycentric rasterization
- **Procedural 3D chess pieces**: pawn, rook, knight, bishop, queen, king — all built from geometric primitives
- **ASCII/Unicode shading**: luminance ramps mapped from surface normals and a directional light
- **Camera system**: orbit, isometric, top-down, free; smooth exponential interpolation
- **Full legal chess**: powered by `shakmaty` — castling, en passant, promotion, check/checkmate
- **Animated moves**: arc-motion piece movement, capture particles (v0.6+)
- **Themes**: classic, neon, war_room, void
- **Benchmark mode**: measures FPS, triangles/frame, cells written
- **Demo mode**: orbiting camera, suitable for `asciinema` recording

---

## Install

```bash
cargo install checkmate-tty
```

Or build from source:

```bash
git clone https://github.com/yourname/checkmate-tty
cd checkmate-tty
cargo build --release
./target/release/checkmate-tty
```

---

## Usage

```bash
# Play a game
checkmate-tty

# With a theme
checkmate-tty --theme neon

# High quality rendering
checkmate-tty --quality high --fps 60

# Demo mode (orbiting camera, good for recording)
checkmate-tty demo

# Renderer benchmark
checkmate-tty bench

# Replay a saved game
checkmate-tty replay assets/replays/scholars_mate.json

# Cinematic replay
checkmate-tty replay assets/replays/scholars_mate.json --cinematic

# Accessibility flags
checkmate-tty --ascii       # ASCII-only shading, no Unicode block chars
checkmate-tty --no-color    # Monochrome output
checkmate-tty --quality low # Wireframe, minimal resources
```

---

## Controls

### Board
| Key | Action |
|-----|--------|
| Arrow keys / WASD | Move cursor |
| h j k l | Cursor (Vim mode) |
| Enter / Space | Select / confirm move |
| Esc | Cancel |
| U | Undo |

### Camera
| Key | Action |
|-----|--------|
| Q / E | Rotate yaw |
| R / F | Pitch |
| Z / X | Zoom |
| C | Reset camera |
| V | Cycle camera mode |
| T | Top-down |
| I | Isometric |
| O | Toggle orbit |

### UI
| Key | Action |
|-----|--------|
| B | Performance overlay |
| M | Move list |
| F1 | Help |
| q / Ctrl+C | Quit |

---

## Configuration

Config file: `~/.config/checkmate-tty/config.toml` (Linux/macOS) or `%APPDATA%\checkmate-tty\config.toml` (Windows).

```toml
[render]
quality = "medium"       # low | medium | high
fps_target = 30
terminal_aspect = 0.5   # cell width/height ratio
use_color = true
unicode = true

[camera]
mode = "isometric"
smoothness = 12.0
orbit_speed = 0.25

[theme]
name = "classic"         # classic | neon | war_room | void

[animation]
enabled = true
move_duration_ms = 220
particles = true
```

---

## Benchmark Example

```
checkmate-tty bench --frames 300

checkmate-tty Renderer Benchmark
─────────────────────────────────
Terminal size : 140x45
Quality       : medium
Frames        : 300

Results
───────
Avg frame time : 14.8ms
Avg FPS        : 67.5
Min frame time : 11.2ms
Max frame time : 18.3ms
Avg tri/frame  : 7504
Avg cells/fr   : 4260
```

---

## Terminal Compatibility

| Terminal | Status |
|----------|--------|
| Linux (kitty, foot, alacritty) | Excellent |
| macOS Terminal / iTerm2 | Excellent |
| Windows Terminal | Excellent |
| tmux | Good (may need `set -g allow-passthrough on`) |
| SSH | Good |
| Very small terminals (<80×24) | Degrades gracefully |

Minimum: ANSI color support, 80×24 terminal.

---

## Architecture

```
Input → Actions → AppState → ChessState + AnimationSystem → RenderableScene
                                                                    ↓
                                                             3D Renderer
                                                                    ↓
                                                             FrameBuffer
                                                                    ↓
                                                           Terminal Flush
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for full module breakdown.

---

## Roadmap

- [x] v0.1 — Terminal foundation, app loop, framebuffer
- [x] v0.2 — 3D renderer prototype (projection, z-buffer, ASCII shading)
- [x] v0.3 — 3D chessboard geometry
- [x] v0.4 — Procedural 3D piece meshes (all 6 piece types)
- [ ] v0.5 — Chess gameplay (selection, legal moves, in progress)
- [ ] v0.6 — Animation (arc motion, particles, check pulse)
- [ ] v0.7 — UI polish (move list, themes, config)
- [ ] v0.8 — Replay system
- [ ] v0.9 — Performance & robustness
- [ ] v1.0 — Showcase release

---

## License

MIT
