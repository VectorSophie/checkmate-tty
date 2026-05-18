# checkmate-tty — Themes

## Classic

Default. Neutral tones, readable contrast.

- Board light: gray (ANSI 250)
- Board dark: brown (ANSI 130)
- White pieces: white (ANSI 255)
- Black pieces: dark gray (ANSI 240)
- Highlights: yellow (ANSI 226)
- Background: black

## Neon

Cyber style. High contrast, vivid colors.

- Board light: bright cyan (ANSI 51)
- Board dark: dark blue (ANSI 17)
- White pieces: bright white (ANSI 231)
- Black pieces: magenta (ANSI 200)
- Highlights: green (ANSI 46)
- Background: near-black

## War Room

Monochrome green. Tactical display aesthetic.

- Board: two shades of green (ANSI 22 / ANSI 28)
- White pieces: bright green (ANSI 82)
- Black pieces: dark green (ANSI 22)
- Highlights: blinking cursor-green
- Background: black

## Void

Minimal dark. Dramatic shadows.

- Board light: dark slate (ANSI 236)
- Board dark: black (ANSI 232)
- White pieces: off-white (ANSI 253)
- Black pieces: dark charcoal (ANSI 235)
- Highlights: deep red (ANSI 124)
- Background: pure black

## Theme Format (TOML)

```toml
[theme.board]
light = 250
dark  = 130

[theme.pieces.white]
primary = 255
base    = 252
accent  = 226

[theme.pieces.black]
primary = 240
base    = 236
accent  = 202

[theme.ui]
border   = 244
text     = 255
selected = 226

[theme.shading]
ramp = " .:-=+*#%@"
```
