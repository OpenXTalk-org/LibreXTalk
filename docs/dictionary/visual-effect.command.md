---
name: visual effect
type: command
layer: core syntax, engine, backend
status: built
synonyms: visual
rules: VFX-1, VFX-2, VFX-3
compat: HyperCard, LiveCode
platforms: all
---

# visual effect

Chooses how the next card change looks.

## Syntax

```syntax
visual [effect] <effect> [<direction>] [<speed>]
go <card> with visual [effect] <effect> [<direction>] [<speed>]
unlock screen with visual [effect] <effect> [<direction>] [<speed>]
```

## Description

| effect | directions |
|---|---|
| `plain`, `dissolve` | none |
| `wipe`, `scroll`, `push` | `left` (the default), `right`, `up`, `down` |
| `barn door`, `iris`, `zoom` | `open` (the default), `close`; `zoom in` and `zoom out` too |

The speed is `very slow`, `slow`, `fast`, or `very fast` (`slowly` and `quickly` work too). `visual effect` waits for the next card change in the same script; one nothing uses is dropped when the script ends. `to black` and the like are read and not drawn yet. An unknown effect is a syntax error. A web page draws the effect; `answer effect` offers them all. The names are HyperCard's, as remembered.

## Examples

```xtalk
create card "Two"
go first card
visual effect wipe left fast
go next card
put the short name of this card
```

```output
Two
```

## Related

[`go`](go.command.md), [`lock screen`](lock-screen.command.md), [`answer`](answer.command.md)
