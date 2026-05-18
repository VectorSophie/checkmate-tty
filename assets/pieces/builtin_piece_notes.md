# Built-in Piece Geometry Notes

All pieces are built from stacked geometric primitives (cylinders, cones, frustums).

See `src/geometry/piece_mesh.rs` for implementation.
See `docs/PIECE_MODELING.md` for design rationale.

## Quick Reference

| Piece | Key Silhouette Feature | Segment Count (medium) |
|-------|----------------------|----------------------|
| Pawn | Rounded dome top | 8 |
| Rook | Flat top with 4 crenellations | 8 |
| Knight | Angled head wedge | 8 |
| Bishop | Tall pointed mitre | 8 |
| Queen | 5 crown spikes | 8 |
| King | Cross on crown cap | 8 |
