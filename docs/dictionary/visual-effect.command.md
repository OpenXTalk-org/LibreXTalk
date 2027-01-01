---
name: visual effect
type: command
layer: core syntax, engine, backend
status: built
synonyms: visual
rules: VFX-1, VFX-2, VFX-3, VFX-7, VFX-8, VFX-9, VFX-10, VFX-11, VFX-12, VFX-13, VFX-14, VFX-15, VFX-16, VFX-17
compat: HyperCard, LiveCode
platforms: all
---

# visual effect

Chooses how the next card change looks.

## Syntax

```syntax
visual [effect] <effect> [<direction>] [<speed>] [to <image>]
go <card> with visual [effect] <effect> [<direction>] [<speed>]
unlock screen with visual [effect] <effect> [<direction>] [<speed>]
```

## Description

Every effect stays inside the stack's window: cards that slide, turn, or grow are clipped at its edges, under its title bar and menubar (VFX-12).

| effect | directions |
|---|---|
| `plain`, `dissolve` | none |
| `wipe`, `push` | `down` (the default), `up`, `left`, `right` |
| `scroll` | `left` (the default), `right`, `up`, `down` |
| `barn door`, `iris`, `zoom` | `open` (the default), `close`; `zoom in` and `zoom out` too |
| `reveal` (the old card slides away) | `down` (the default), `up`, `left`, `right` |
| `shrink to`, `stretch from` (or just `shrink`, `stretch`) | `top` (the default), `center`, `bottom` |
| `venetian blinds`, `checkerboard` | none |
| `curl` (a page turns: `left` and `up` turn the old card over, `right` and `down` turn the new one back) | `left` (the default), `right`, `up`, `down` |
| `flip` (like a playing card) | `left` (the default), `right` |
| `cut` | the same as `plain` |

The speed is `very slow`, `slow`, `fast`, or `very fast` (`slowly` and `quickly` work too). The word `effect` can be left out: `visual dissolve`. `visual effect` waits for the next card change in the same script; one nothing uses is dropped when the script ends. With `to black`, `white`, `gray`, or `inverse`, the effect ends on that instead of the card; `to card` is the usual. Of two names together, as in `scroll reveal right`, the last counts (VFX-15). An effect plays on the whole card, in a rect given by [`lock screen for visual effect in rect`](lock-screen.command.md) (VFX-16), or where a control is that [`hide`](hide.command.md) or [`show`](show.command.md) changes (VFX-17). Several effects before one card change play in order, so `visual effect dissolve to black` and then `visual effect dissolve` fades out and in. The effect can also be a variable or other value (`visual effect tEffect very fast`); one that turns out to be unknown plays as `plain`. An unknown effect written in the script is a syntax error. A web page draws the effect; `answer effect` offers them all. The names are HyperCard's, as remembered.

For scripts that also run in OpenXTalk, put `visual effect` on a line of its own before `go`, with the name in quotes: `visual effect "push left" fast`. OpenXTalk doesn't compile `go <card> with visual effect ...`, which is libreXTalk's own, and with its variable checking on it refuses names without quotes.

## Examples

```xtalk
create card "Two"
go first card
visual effect "wipe left" fast
go next card
put the short name of this card
```

```output
Two
```

## Related

[`go`](go.command.md), [`lock screen`](lock-screen.command.md), [`answer`](answer.command.md)

After `with` in `go` and `unlock screen`, an effect held in a variable may leave out `visual effect`: `unlock screen with theEffect` (VFX-13), which OpenXTalk compiles too. In a stack with [HCAddressing](HCAddressing.property.md) on, a variable among the effect's words is its value, as in HyperCard: `unlock screen with wipe whichWay`.
