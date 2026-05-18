# checkmate-tty — Performance

## Targets

| Quality | Terminal | FPS |
|---------|----------|-----|
| Low | 80×25 | 30+ |
| Medium | 100×35 | 30+ |
| High | 140×45 | 30–60 |

## Profiling Command

```
checkmate-tty bench
```

Renders 300 frames, full board with all 32 pieces, rotating camera, optional particles. Outputs:

```
Terminal size:   140x45
Quality:         medium
Frames:          300
Avg frame time:  14.8ms
Avg FPS:         67.5
P95 frame time:  18.2ms
Vertices/frame:  1840
Triangles/frame: 2150
Cells written:   4260
Terminal writes: 1
```

## Bottlenecks

### 1. Terminal flushing
Each frame: 1 `flush()` call. All cells batched with `queue!`.
Mitigation: dirty-cell tracking reduces write volume by ~70–90% when board is stable.

### 2. Triangle rasterization
~3500 triangles × bounding box × edge tests.
Mitigation: triangle counts are low (terminal resolution punishes density anyway). Pre-cull back-faces.

### 3. Per-frame allocations
Mitigation: all buffers pre-allocated at startup. Particle pool is fixed-size. Scene list reuses a pre-allocated `Vec`.

### 4. ANSI color changes
Each color change is ~10–20 bytes. Pieces of the same color written consecutively skip redundant color resets.
Mitigation: sort draw calls by material before flush.

## Memory Layout

All hot data is contiguous:

```rust
struct FrameBuffer {
    chars:  Vec<char>,   // current frame
    fgs:    Vec<Color>,
    bgs:    Vec<Color>,
    depths: Vec<f32>,    // 1/z
    prev_chars: Vec<char>, // previous frame for dirty compare
    prev_fgs:   Vec<Color>,
    dirty:  Vec<bool>,
}
```

Separate arrays enable fast SIMD-friendly comparison for dirty detection.

## Frame Pacing

```rust
let frame_target = Duration::from_secs_f64(1.0 / fps_target as f64);
let elapsed = frame_start.elapsed();
if elapsed < frame_target {
    std::thread::sleep(frame_target - elapsed);
}
```

On Windows, `sleep` granularity is ~15ms. For sub-15ms precision, use `spin_sleep` crate or busy-wait the last millisecond.

## Quality Knobs

Exposed in config and CLI:

```toml
[render]
quality = "medium"      # low | medium | high
fps_target = 30
dirty_flush = true
show_perf = false
```

Low quality: wireframe pieces, no particles, half segment counts.
High quality: doubled segments, more particles, optional ambient occlusion pass.
