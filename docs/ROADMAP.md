# checkmate-tty — Roadmap

## v0.1 — Terminal Foundation
- [x] Rust project init, Cargo.toml
- [ ] crossterm raw mode + alternate screen
- [ ] Framebuffer + dirty-cell flush
- [ ] App loop: delta time, frame cap, non-blocking input
- [ ] Panic hook (restore terminal before backtrace)
- [ ] FPS counter overlay

## v0.2 — 3D Prototype
- [ ] glam Vec3/Mat4 camera + projection
- [ ] Rotating shaded test cube
- [ ] Z-buffer depth test
- [ ] ASCII shading ramp (luminance → char)
- [ ] Basic benchmark output

## v0.3 — 3D Chessboard
- [ ] Board mesh (8×8 quads, thickness, border)
- [ ] Camera: orbit, zoom, pitch, isometric, top-down
- [ ] Terminal aspect correction
- [ ] 30 FPS at 100×35 verified

## v0.4 — Procedural Piece Meshes
- [ ] Primitive builders: cylinder, cone, frustum
- [ ] All 6 piece types, all 32 pieces on board
- [ ] Wireframe + filled render paths
- [ ] Low/Medium/High detail levels

## v0.5 — Chess Gameplay
- [ ] shakmaty integration (legal moves, check, castling, en passant, promotion)
- [ ] Board cursor + selection
- [ ] Legal move square highlights
- [ ] Promotion dialog
- [ ] Game status panel

## v0.6 — Animation
- [ ] Timeline + easing system
- [ ] Piece move arc (y-lift peak at mid-move)
- [ ] Capture shatter particles
- [ ] Check pulse effect
- [ ] Checkmate cinematic camera

## v0.7 — UI and Themes
- [ ] Status panel, move list, captured pieces, help overlay
- [ ] Themes: classic, neon, war_room, void
- [ ] Config file loading (TOML)

## v0.8 — Replay
- [ ] Replay event recorder
- [ ] JSON save/load
- [ ] Step/autoplay replay viewer
- [ ] Cinematic replay mode

## v0.9 — Performance and Robustness
- [ ] `checkmate-tty bench` command
- [ ] Dirty-flush optimization
- [ ] Terminal resize handling
- [ ] Full error handling + terminal cleanup

## v1.0 — Showcase Release
- [ ] Complete documentation
- [ ] Demo mode (`checkmate-tty demo`)
- [ ] Sample replays (Scholar's Mate, Opera Game)
- [ ] README with GIF placeholder
- [ ] Release tag
