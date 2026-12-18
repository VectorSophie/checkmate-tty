# checkmate-tty — Architecture

## Overview

checkmate-tty is a real-time terminal 3D chess arena. Its architecture separates concerns into eight subsystems that communicate through well-defined interfaces.

```
flowchart TD
    Input[Input Events] --> Actions[Action Mapper]
    Actions --> App[App State]
    App --> Chess[Chess State]
    App --> Animation[Animation System]
    Animation --> Scene[Renderable Scene]
    Chess --> Scene
    Scene --> Renderer[3D Renderer]
    Renderer --> FrameBuffer[Framebuffer]
    FrameBuffer --> Terminal[Terminal Flush]
    App --> UI[UI Panels]
    UI --> FrameBuffer
```

## Module Responsibilities

### `chess/`

Owns all game logic. Wraps `shakmaty`. Does **not** know about rendering.

- `state.rs` — board state, turn, game result, legal moves
- `moves.rs` — move validation, application, history
- `notation.rs` — SAN/UCI formatting
- `fen.rs` — FEN load/save
- `pgn.rs` — PGN import/export

### `render/`

Owns the 3D rendering pipeline. Does **not** know about chess rules.

- `framebuffer.rs` — frame under construction: a `vcts_ttylib` cell buffer plus cell and half-block pixel depth buffers
- `terminal.rs` — terminal session (raw mode, alternate screen, panic restore) and differential output via `vcts_ttylib`
- `renderer.rs` — scene → framebuffer orchestration
- `camera.rs` — view matrix, orbit, smooth motion
- `projection.rs` — perspective and orthographic matrices
- `raster.rs` — triangle rasterization (barycentric)
- `zbuffer.rs` — depth test helpers
- `lighting.rs` — directional light, normal dot product
- `shading.rs` — brightness → ASCII ramp
- `theme.rs` — color palette, material definitions
- `viewport.rs` — screen size, aspect correction

### `geometry/`

Owns mesh data. No rendering, no chess.

- `mesh.rs` — `Vertex`, `Triangle`, `Mesh` types
- `primitive.rs` — cylinder, cone, frustum, sphere builders
- `transform.rs` — `ModelInstance` with `Mat4` transform
- `board_mesh.rs` — 8×8 board geometry
- `piece_mesh.rs` — procedural piece builders per `PieceKind`
- `obj.rs` — optional OBJ loader for future custom pieces

### `animation/`

Owns time-based state interpolation. No chess logic, no terminal writes.

- `tween.rs` — easing functions
- `timeline.rs` — animation queue
- `piece_anim.rs` — move arc, capture shatter
- `camera_anim.rs` — cinematic camera paths
- `particles.rs` — particle pool, update, lifetime

### `ui/`

Owns overlay panels drawn after the 3D scene. No game logic.

- `layout.rs` — terminal-size-aware panel regions
- `panels.rs` — panel renderer (writes to framebuffer cells)
- `status.rs` — side to move, check, result
- `move_list.rs` — scrolling move history
- `help.rs` — keybinding overlay
- `promotion.rs` — promotion piece picker

### `input/`

Maps raw key events to semantic actions.

- `bindings.rs` — default key map, user overrides
- `actions.rs` — `Action` enum
- `cursor.rs` — board square cursor state

### `replay/`

Records and plays back game events.

- `event.rs` — `ReplayEvent` (move, clock, result)
- `recorder.rs` — append events during play
- `playback.rs` — step through events
- `format.rs` — JSON serialization

### `engine/`

Optional Stockfish integration via UCI subprocess.

- `uci.rs` — UCI protocol state machine
- `stockfish.rs` — process spawn, send/receive

## Data Flow (One Frame)

```
1. poll_input()         → Vec<Action>
2. apply_actions()      → update ChessState, AnimationTimeline, Camera
3. advance_animations() → dt → ModelInstance positions updated
4. build_scene()        → Vec<ModelInstance> (board + pieces + particles)
5. render_scene()       → rasterize all instances into FrameBuffer
6. render_ui()          → overlay panels drawn on top
7. flush_framebuffer()  → changes since the last frame written to terminal (one write)
8. sleep_remainder()    → wait until next frame interval
```

## Key Invariants

- **Chess state never mutates during rendering.** Rendering reads a snapshot.
- **Animation system never reads chess rules.** It receives start/end positions.
- **Renderer never allocates.** All buffers are pre-allocated at startup.
- **Terminal is always restored on exit or panic.**
- **Input never blocks.** `poll()` with zero timeout only.

## Type Index

Core rendering types live in `render/framebuffer.rs`; cells, colours, depth buffers and terminal output come from the `vcts-ttylib` crate.
Core chess types live in `chess/state.rs`.
Core geometry types live in `geometry/mesh.rs`.
Core animation types live in `animation/timeline.rs`.
