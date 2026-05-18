# checkmate-tty — Piece Modeling

## Philosophy

Each chess piece is built from stacked geometric primitives: cylinders, cones, and frustums. No external assets. Geometry is generated procedurally at startup and reused for all instances of that piece type.

Silhouette recognition matters more than polygon count at terminal resolution.

## Coordinate System

Pieces are modeled in local space centered at origin:
- Y-axis: up
- XZ-plane: base footprint
- Y=0: base bottom
- Piece grows upward along +Y

World placement: the game translates and scales each instance to its board square.

## Piece Heights (world units, square = 1.0)

| Piece | Height | Base Radius |
|-------|--------|------------|
| Pawn | 0.75 | 0.30 |
| Rook | 0.90 | 0.32 |
| Knight | 0.95 | 0.30 |
| Bishop | 1.05 | 0.28 |
| Queen | 1.20 | 0.32 |
| King | 1.25 | 0.32 |

## Primitive Builders

```rust
fn cylinder(radius: f32, height: f32, segments: u32, y_bottom: f32) -> Mesh
fn cone(base_radius: f32, height: f32, segments: u32, y_bottom: f32) -> Mesh
fn frustum(r_bottom: f32, r_top: f32, height: f32, segments: u32, y_bottom: f32) -> Mesh
fn disk(radius: f32, segments: u32, y: f32) -> Mesh  // cap
```

## Piece Constructions

### Pawn
```
Disk cap         y=0.75, r=0.18
Sphere approx    y=0.58–0.72, r=0.18  (frustum stack or sphere subdiv)
Tapered neck     y=0.45–0.58, frustum r=0.12→0.18
Collar           y=0.38–0.45, cylinder r=0.20
Tapered body     y=0.20–0.38, frustum r=0.22→0.20
Base ring        y=0.00–0.20, cylinder r=0.30
```

### Rook
```
4× small cyl     y=0.80–0.90, r=0.08  (crenellations, offset from center)
Top platform     y=0.72–0.80, cylinder r=0.28
Tower            y=0.20–0.72, cylinder r=0.28
Collar           y=0.14–0.20, frustum  r=0.28→0.32
Base ring        y=0.00–0.14, cylinder r=0.32
```

### Knight
```
Ear spike        y=0.90–0.95, tiny cone
Head wedge       y=0.65–0.90, angled frustum (asymmetric, ~r=0.18)
Neck             y=0.45–0.65, frustum r=0.14→0.20 (tilted slightly)
Collar           y=0.38–0.45, cylinder r=0.22
Body             y=0.20–0.38, cylinder r=0.24
Base ring        y=0.00–0.20, cylinder r=0.30
```
Knight head is the most complex; use an asymmetric frustum stack that reads as a horse profile at typical camera angles.

### Bishop
```
Ball finial      y=0.95–1.05, sphere approx r=0.08
Tall spike       y=0.70–0.95, cone r=0.08
Mitre body       y=0.42–0.70, frustum r=0.08→0.20
Collar           y=0.35–0.42, cylinder r=0.22
Tapered body     y=0.15–0.35, frustum r=0.24→0.22
Base ring        y=0.00–0.15, cylinder r=0.28
```

### Queen
```
5 crown spikes   y=1.10–1.20, cones r=0.04, evenly spaced around circle
Crown ring       y=1.00–1.10, cylinder r=0.20
Neck             y=0.78–1.00, frustum r=0.16→0.20
Body             y=0.28–0.78, frustum r=0.26→0.20
Collar           y=0.18–0.28, frustum r=0.28→0.26
Base ring        y=0.00–0.18, cylinder r=0.32
```

### King
```
Horizontal bar   y=1.18–1.25, thin cylinder (horizontal, cross arm)
Vertical bar     y=1.08–1.25, thin cylinder (vertical, cross stem)
Crown cap        y=0.96–1.08, frustum r=0.20→0.16
Neck             y=0.78–0.96, frustum r=0.16→0.20
Body             y=0.28–0.78, frustum r=0.26→0.20
Collar           y=0.18–0.28, frustum r=0.28→0.26
Base ring        y=0.00–0.18, cylinder r=0.32
```

## Detail Levels

| Level | Cylinder Segments | Sphere Segments | Triangle Budget |
|-------|------------------|----------------|----------------|
| Low | 6 | 4 | ~60/piece |
| Medium | 8 | 6 | ~100/piece |
| High | 12 | 8 | ~160/piece |

## Materials

Each piece has a `MaterialId` that the theme resolves to colors and shading ramps.

| Material | White piece | Black piece |
|----------|-------------|------------|
| Primary | Bright ANSI color, full ramp | Dark ANSI color, narrower ramp |
| Base | Slightly darker | Slightly darker |
| Accent | Crown/cross highlight | Crown/cross highlight |

In monochrome mode: white pieces use upper half of ASCII ramp; black pieces use lower half.
