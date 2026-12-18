# checkmate-tty — Renderer

## Framebuffer

The renderer draws into an off-screen grid of `vcts_ttylib::Cell` values (glyph, fg, bg), one per terminal character position, with a separate depth buffer holding 1/z per cell (higher = closer; on ties the earlier write wins). In half-block mode the scene is rasterized into a pixel canvas at twice the vertical resolution with its own depth buffer, then composited into the cell grid as `▀`/`▄` characters.

Diffing against the previous frame is done by `vcts_ttylib::output::Renderer`, which writes only the changed cells, in a single write per frame.

## Rendering Pipeline

```
ModelInstance (world space)
  → model_matrix * view_matrix * proj_matrix  (clip space)
  → perspective divide (NDC)
  → viewport transform (screen pixels)
  → triangle rasterization
  → depth test per cell
  → shading (ASCII char + ANSI color)
  → FrameBuffer write
```

## Perspective Projection

```rust
let proj = Mat4::perspective_rh(fov_y_radians, aspect_ratio, near, far);
let view = Mat4::look_at_rh(camera.position, camera.target, Vec3::Y);
let mvp  = proj * view * model_matrix;

// For each vertex:
let clip = mvp * Vec4::new(v.x, v.y, v.z, 1.0);
let ndc  = clip.xyz() / clip.w;
let sx   = (ndc.x + 1.0) * 0.5 * screen_width;
let sy   = (1.0 - ndc.y) * 0.5 * screen_height;
```

### Terminal Aspect Correction

Terminal characters are approximately twice as tall as they are wide. Without correction, rendered circles become ovals.

```rust
const CELL_ASPECT: f32 = 0.5; // adjust if terminal font differs
let aspect_ratio = (width as f32 / height as f32) * CELL_ASPECT;
```

User can override with `terminal_aspect` in config or `--aspect` CLI flag.

## Z-Buffer

Each cell stores `depth: f32 = 1/z`. Initialized to 0.0 (represents infinity).

```rust
fn depth_test(cell: &mut Cell, new_depth: f32) -> bool {
    if new_depth > cell.depth {
        cell.depth = new_depth;
        true  // write this fragment
    } else {
        false // occluded
    }
}
```

Using `1/z` means no special initialization and naturally handles perspective-correct depth interpolation across triangles.

## Triangle Rasterization

Barycentric rasterization via edge functions:

```rust
fn edge(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

// Inside test: all three edge values must be >= 0
let w0 = edge(v1, v2, p);
let w1 = edge(v2, v0, p);
let w2 = edge(v0, v1, p);
let inside = w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0;
```

Depth is interpolated in `1/z` space:

```rust
let area = edge(v0, v1, v2);
let l0 = w0 / area;
let l1 = w1 / area;
let l2 = w2 / area;
let ooz = l0 / z0 + l1 / z1 + l2 / z2;
```

## ASCII Shading

```rust
const RAMP_ASCII:   &str = " .:-=+*#%@";
const RAMP_UNICODE: &str = " ·░▒▓█";

fn shade(brightness: f32, unicode: bool) -> char {
    let ramp = if unicode { RAMP_UNICODE } else { RAMP_ASCII };
    let len = ramp.chars().count();
    let idx = (brightness.clamp(0.0, 1.0) * (len - 1) as f32) as usize;
    ramp.chars().nth(idx).unwrap_or(' ')
}
```

## Lighting

```rust
let ambient  = 0.25_f32;
let diffuse  = 0.75_f32;
let light_dir = Vec3::new(0.5, 1.0, -0.5).normalize();

let brightness = ambient + diffuse * normal.dot(light_dir).max(0.0);
```

Optional rim light (back-lit outline) for piece readability at low quality.

## Quality Levels

| Level | Piece render | Board | Particles | FPS target |
|-------|-------------|-------|-----------|-----------|
| Low | Wireframe | Flat | None | 20+ |
| Medium | Filled + shaded | Shaded | Basic | 30+ |
| High | Full shaded + more segments | Full | Full | 30–60 |

## Terminal Output

```rust
queue!(stdout, terminal::BeginSynchronizedUpdate)?;
for (idx, cell) in framebuffer.dirty_cells() {
    let (x, y) = idx_to_xy(idx);
    queue!(
        stdout,
        cursor::MoveTo(x, y),
        style::SetForegroundColor(cell.fg),
        style::SetBackgroundColor(cell.bg),
        style::Print(cell.ch),
    )?;
}
queue!(stdout, terminal::EndSynchronizedUpdate)?;
stdout.flush()?;
```

Single `flush()` call per frame = one system call, regardless of how many cells changed.
