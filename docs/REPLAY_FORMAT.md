# checkmate-tty — Replay Format

## Schema (JSON)

```json
{
  "version": 1,
  "initial_fen": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
  "events": [
    {
      "type": "move",
      "from": "e2",
      "to":   "e4",
      "san":  "e4",
      "promotion": null,
      "time_ms": 0
    },
    {
      "type": "move",
      "from": "e7",
      "to":   "e5",
      "san":  "e5",
      "promotion": null,
      "time_ms": 1200
    }
  ],
  "result": "1-0",
  "metadata": {
    "white": "Player1",
    "black": "Player2",
    "date":  "2026-01-01",
    "event": "Local game"
  }
}
```

## Event Types

| Type | Fields |
|------|--------|
| `move` | from, to, san, promotion, time_ms |
| `resign` | color, time_ms |
| `offer_draw` | color, time_ms |
| `accept_draw` | time_ms |
| `clock` | white_ms, black_ms, time_ms |

## CLI Usage

```
checkmate-tty replay game.json
checkmate-tty replay game.json --cinematic
checkmate-tty replay game.json --speed 1.5
checkmate-tty replay game.json --from-move 10
```

## Auto-save

After each game, a replay is auto-saved to:
- Linux/macOS: `~/.local/share/checkmate-tty/replays/YYYY-MM-DD_HHmmss.json`
- Windows: `%APPDATA%\checkmate-tty\replays\`
