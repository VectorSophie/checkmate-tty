# checkmate-tty — Engineering Research Document

## Executive Summary

checkmate-tty is a real-time 3D ASCII chess arena for the terminal, implemented in Rust. This document records the engineering research that informed all technical decisions before implementation began.

**Key findings:**

| Area | Decision |
|------|----------|
| 3D projection | Perspective: `x' = K1*x/(K2+z)` |
| Visibility | Per-cell z-buffer storing `1/z` |
| Rasterization | Barycentric via edge functions |
| Terminal crate | `crossterm 0.28` (Windows + sync updates) |
| Chess library | `shakmaty 0.27` (variants, PGN, ergonomics) |
| Math library | `glam 0.29` (SIMD-accelerated, game-optimized) |
| Piece geometry | Procedural stacked cylinders/cones/frustums |
| Frame rate target | 30 FPS stable at 100×35, 60 FPS on larger terminals |
| Flicker prevention | `BeginSynchronizedUpdate` + dirty-cell tracking |

---

## 1. Prior Art Table

| Project | Language | Technique | Projection | Shading | Notes |
|---------|----------|-----------|------------|---------|-------|
| donut.c | C | Torus point cloud | Perspective K1/(K2+z) | Luminance → ASCII ramp | Gold standard reference |
| ASCII-renderer | C | Triangle rasterizer | Perspective | Normal dot light | Uses threads + ncurses |
| chess-tui | Rust | 2D TUI grid | None | None | Most mature terminal chess; no 3D |
| asciimare | Python | Voxel raycaster | Ray marching | Distance fog | Wrong technique for us |
| tinyrenderer | C++ | Full SW pipeline | Perspective | Phong | Best pedagogical reference |

---

## 2. Donut.c Rendering Principles

Andy Sloane's donut.c (2006) packs a complete 3D graphics pipeline into ~140 characters of obfuscated C.

### Geometry Generation

The torus surface is parameterized by two angles (θ, φ):

```
x = (R2 + R1*cos(θ)) * cos(φ)
y = (R2 + R1*cos(θ)) * sin(φ)
z = R1 * sin(θ)
```

Then two frame rotations (A, B) are applied via precomputed sin/cos, producing world-space (x, y, z).

### Perspective Projection

```
x_screen = K1 * x / (K2 + z)
y_screen = K1 * y / (K2 + z)
```

- K1: scale (controls rendered size)
- K2: camera offset (controls perspective depth)
- No matrix needed — just scalar division

### Z-Buffer

Stores `1/z` (inverse depth). Initialized to 0 (= infinite distance).

```c
float ooz = 1.0f / z;
if (ooz > zbuf[pixel]) {
    zbuf[pixel] = ooz;
    output[pixel] = luminance_char;
}
```

Benefit of `1/z`: naturally represents "far" as 0, "near" as large positive. No sentinel value required.

### Luminance Mapping

Surface normal is computed analytically from the torus equations. Dot product with light direction `(0, 1, -1)` gives luminance L.

Character ramp: `".,-~:;=!*#$@"` (12 chars, dimmest to brightest)

```c
int luminance_idx = (int)(8 * L);
if (luminance_idx > 0) output[pixel] = ".,-~:;=!*#$@"[luminance_idx];
```

### Screen Update

Double buffer: render into char array, then write entire array to stdout in one pass. No per-cell cursor positioning needed for the original (it uses `\r\n` rows). Modern adaptation uses dirty-cell ANSI positioning.

### Translation to checkmate-tty

| donut.c concept | checkmate-tty equivalent |
|----------------|--------------------------|
| Torus θ/φ parametrization | Mesh vertex arrays (pre-built) |
| Frame rotation A, B | Camera view matrix (Mat4) |
| `K1*x/(K2+z)` projection | Full 4×4 perspective projection matrix |
| `1/z` z-buffer | `FrameBuffer::depth` per cell |
| Luminance → ASCII ramp | Normal dot light → ASCII density ramp |
| Single stdout write | Batched crossterm queue + dirty flush |

---

## 3. Terminal Rendering Crate Decision

### Comparison

| Feature | crossterm | termion | ratatui |
|---------|-----------|---------|---------|
| Windows | Yes | No | Via backend |
| Raw mode | Full | Full | Via backend |
| Synchronized updates | Yes (0.27+) | No | Via backend |
| Batched writes | `queue!` macro | Manual write | Via backend |
| Custom 3D rendering | Direct | Direct | Awkward |
| Maintenance | Active | Moderate | Active |

### Decision: crossterm

Reasons:
- Windows Terminal support (targets platform)
- `BeginSynchronizedUpdate` / `EndSynchronizedUpdate` for flicker-free frames
- `queue!` macro batches all output into a single `flush()` system call
- Raw mode and alternate screen in one crate

ratatui is used only for optional UI panels (move list, status). It does not drive the 3D renderer.

### Flicker Prevention

```rust
queue!(stdout, terminal::BeginSynchronizedUpdate)?;
// write all dirty cells
queue!(stdout, terminal::EndSynchronizedUpdate)?;
stdout.flush()?;
```

Terminal holds off compositing until `EndSynchronizedUpdate` — no tearing or partial frames.

### Dirty-Cell Strategy

Each `Cell` in the framebuffer has a `dirty: bool`. Each frame:
1. Render 3D scene into new framebuffer
2. Compare with previous framebuffer
3. Write only cells where `new != prev`
4. Expected: 10–30% dirty per frame during animation; <5% when idle

---

## 4. Chess Library Decision

### Comparison

| Feature | shakmaty | cozy-chess | pleco |
|---------|----------|------------|-------|
| Legal moves | Iterator | Callback | Iterator |
| FEN | Yes | Yes | Yes |
| PGN | Via pgn-reader | No | No |
| Variants | 8+ | Chess960 | Standard |
| Maintenance | Active | Active | Stale |
| API ergonomics | Good | Excellent | Complex |

### Decision: shakmaty

Reasons:
- PGN support via companion `pgn-reader` crate — needed for replay/import features
- 8+ chess variants (Chess960, Atomic, Crazyhouse) for potential future expansion
- Zobrist hashing for position comparison
- Active maintenance (Niklas Fiekas, Lichess contributor)
- SAN notation formatting for move list panel

The project spec explicitly lists `shakmaty` as the preferred library.

### Chess responsibilities

| Responsibility | Owner |
|---------------|-------|
| Legal move generation | shakmaty |
| Move application | shakmaty |
| Check/checkmate/stalemate | shakmaty |
| Castling, en passant, promotion | shakmaty |
| FEN loading/saving | shakmaty |
| PGN export/import | shakmaty + pgn-reader |
| Piece positions → render world | checkmate-tty (chess → geometry bridge) |
| Animation timing | checkmate-tty |
| Replay recording | checkmate-tty |

---

## 5. Renderer Architecture Decision

### Pipeline

```
Scene (ModelInstances)
    → Vertex transform (model × view × projection)
    → Clip (discard behind near plane)
    → Screen-space triangles
    → Rasterize (barycentric edge functions)
    → Z-test (1/z per cell)
    → Shading (normal · light → ASCII char + ANSI color)
    → FrameBuffer cells
    → Dirty comparison with previous frame
    → Batched crossterm output
```

### Projection

Standard 4×4 perspective matrix via glam:

```rust
let proj = Mat4::perspective_rh(fov_y_rad, aspect, near, far);
let view = Mat4::look_at_rh(camera.position, camera.target, camera.up);
let mvp = proj * view * model_transform;
```

Terminal aspect correction: terminal cells are ~2× taller than wide. Apply:

```rust
let terminal_aspect = (width as f32) / (height as f32) * CELL_ASPECT;
// CELL_ASPECT ≈ 0.5  (cells are ~2:1 height:width)
```

### Shading

ASCII density ramp (luminance 0.0–1.0 → character):

```
" .:-=+*#%@"   (10 chars, ASCII mode)
" ·░▒▓█"        (6 chars, Unicode mode)
```

Lighting: ambient + diffuse directional

```
brightness = ambient + diffuse * max(dot(normal, light_dir), 0.0)
```

### Staged Plan

| Stage | What | Target Version |
|-------|------|---------------|
| Wireframe | Bresenham lines, no fill | v0.2 debug |
| Filled board | Solid color squares | v0.3 |
| Shaded pieces | Barycentric + normal shading | v0.4 |
| Z-buffered final | Depth test, full occlusion | v0.4+ |

---

## 6. Mesh Strategy Decision

### Decision: Procedural Stacked Primitives

Each piece is built from stacked cylinders, cones, frustums, and sphere approximations. Geometry is generated at startup and reused (no per-frame allocation).

| Piece | Primitives | Triangle Budget |
|-------|-----------|----------------|
| Pawn | Base cyl + tapered body + dome | ~80 |
| Rook | Base cyl + tower cyl + crenellations | ~120 |
| Knight | Base cyl + neck block + head wedge | ~110 |
| Bishop | Base cyl + tapered body + mitre top | ~100 |
| Queen | Base cyl + body + crown ring + spikes | ~150 |
| King | Base cyl + body + crown + cross | ~140 |

Total scene: 32 pieces × ~110 avg = **~3500 triangles/frame**

At 60 edge-function evaluations per triangle per cell: well within CPU budget for 30+ FPS.

### Why not OBJ loading

- Adds asset dependency, breaks portability
- Procedural allows runtime quality levels (Low/Medium/High segment counts)
- Silhouette shape is deterministic without external files
- Easier to ship as single binary

### Unicode fallback

`--ascii` flag disables Unicode. Unicode symbols (♟♜♞♗♕♔) exist only as absolute debug fallback when 3D rendering fails or terminal does not support enough colors/width.

---

## 7. Performance Constraints

### FPS Targets

| Quality | Terminal Size | FPS Target |
|---------|--------------|-----------|
| Low | 80×25 | 30+ |
| Medium | 100×35 | 30+ |
| High | 140×45 | 30–60 |

### Bottlenecks (Expected)

1. **Terminal flushing** — mitigated by dirty-cell tracking and synchronized updates
2. **Triangle rasterization** — mitigated by low triangle counts and terminal's low "pixel" resolution
3. **Per-frame allocation** — mitigated by pre-allocated framebuffer, mesh reuse, particle pools
4. **Style changes** — mitigated by batching all ANSI codes before flush

### Memory Budget

| Buffer | Size at 140×45 |
|--------|---------------|
| FrameBuffer cells | 140×45×(char+colors+depth) ≈ 50 KB |
| Z-buffer | 140×45×4 bytes = 25 KB |
| Previous frame | 50 KB |
| Dirty flags | 140×45×1 byte = 6.3 KB |

Total: ~131 KB. Trivial.

### Output Bandwidth

Full dirty frame (30% cells changed) at 140×45:
- 140×45×0.30 = 1890 cells
- ~15 bytes per cell (MoveTo + char + color) = 28 KB
- At 60 FPS: 1.7 MB/sec

Well within any terminal emulator's throughput.

---

## 8. Compatibility Constraints

### Minimum Requirements

- ANSI color support (VT100 minimum)
- 80×25 terminal (any reasonable modern terminal)
- UTF-8 locale (for Unicode ramp; ASCII fallback available)

### Graceful Fallbacks

| Flag | Effect |
|------|--------|
| `--ascii` | Use ASCII shading ramp; no Unicode block chars |
| `--no-color` | Monochrome output; distinguish pieces by ramp only |
| `--quality low` | Wireframe pieces; 20 FPS target |

### Platform Notes

| Platform | Status |
|----------|--------|
| Linux (any modern terminal) | Primary target |
| macOS Terminal / iTerm2 | Fully supported |
| Windows Terminal (WinTerm) | Supported via crossterm |
| WSL2 | Supported |
| tmux | Supported (synchronized updates may need `set -g allow-passthrough on`) |
| SSH | Supported if terminal on remote end is capable |

### Synchronized Update Support

Terminals that support `\x1b[?2026h` (synchronized rendering):
- kitty, WezTerm, iTerm2 3.4+, Windows Terminal 1.4+, foot

Terminals without support will fall back to dirty-cell rendering with possible minor flicker on fast moves. The application does not crash.

---

## 9. Existing Terminal Chess Projects

### Survey

| Project | Stars | 3D? | Animation? | Rust? |
|---------|-------|-----|-----------|-------|
| chess-tui | 1.7K | No | No | Yes |
| Terminal Chess (Python) | ~200 | No | No | No |
| GNU Chess (terminal) | N/A | No | No | No |
| ncurses chess variants | Various | No | No | Various |

**None** implement real-time 3D piece rendering.

### checkmate-tty Positioning

checkmate-tty is **not** a terminal chess UI. It is a terminal 3D software renderer that happens to play chess. The distinction:

- chess-tui: renders a Unicode symbol grid. Immediate mode TUI.
- checkmate-tty: maintains a 3D scene graph, projects geometry, rasterizes triangles, depth-tests fragments, and flushes a pixel-accurate framebuffer to the terminal.

---

## 10. Final Technical Choices

| Choice | Decision | Rationale |
|--------|----------|-----------|
| Terminal control | crossterm 0.28 | Windows + sync updates |
| Chess rules | shakmaty 0.27 | PGN + variants + ergonomics |
| 3D math | glam 0.29 | SIMD, game-optimized API |
| Projection | 4×4 perspective matrix | Standard, composable |
| Z-buffer | Per-cell `f32` storing `1/z` | O(1) depth test |
| Rasterization | Barycentric edge functions | Correct, simple to implement |
| Piece geometry | Procedural stacked primitives | No assets, quality levels |
| Shading | Normal · directional light → ASCII ramp | donut.c principle |
| Frame pacing | Fixed interval + sleep remainder | Stable FPS |
| Dirty rendering | Per-cell boolean comparison | Bandwidth efficiency |
| Config format | TOML | Human-friendly, serde support |
| Replay format | JSON | Portable, human-readable |

---

## 11. Risks and Mitigations

| Risk | Mitigation |
|------|-----------|
| Terminal too slow for 30 FPS | Dirty-cell tracking; quality levels; benchmark mode |
| Windows Console API overhead | crossterm batches all calls; synchronized updates |
| shakmaty API changes | Pin version; wrap in chess module |
| Piece silhouettes unreadable at small terminal | Quality level lowers detail; min terminal size check |
| Terminal does not support sync updates | Detect and fall back to dirty-only strategy |
| glam SIMD not available | glam falls back to scalar; no code change needed |
| Panic leaves terminal in raw mode | Panic hook restores terminal before printing backtrace |

---

## 12. Implementation Plan

### v0.1 — Terminal foundation
- crossterm raw mode + alternate screen
- Framebuffer + dirty-cell flush
- App loop with delta time + frame cap
- Non-blocking input polling
- Panic hook (restore terminal)
- FPS overlay

### v0.2 — 3D prototype
- glam math module
- Camera + perspective projection
- Rotating shaded test cube
- Z-buffer depth test
- ASCII shading ramp

### v0.3 — 3D chessboard
- Board mesh (8×8 squares, thickness)
- Camera controls (orbit, zoom, pitch)
- Terminal aspect correction
- Performance: 30 FPS at 100×35

### v0.4 — Procedural piece meshes
- Primitive builders (cylinder, cone, frustum, sphere approx)
- All 6 piece types
- Low/medium/high detail levels
- Wireframe + filled render paths

### v0.5 — Chess gameplay
- shakmaty integration
- Board cursor + selection
- Legal move highlights
- Move application + game status

### v0.6 — Animation
- Timeline system
- Piece move arc interpolation
- Capture particles
- Check pulse

### v0.7 — UI + themes
- Status panel, move list, help overlay
- Classic/neon/war_room/void themes
- Config file loading

### v0.8 — Replay
- Record/save/load JSON replay
- Replay playback + cinematic mode

### v0.9 — Performance + robustness
- Benchmark command
- Quality modes
- Terminal resize handling

### v1.0 — Showcase release
- Full playable game
- Demo mode
- Complete documentation
- Example replays
