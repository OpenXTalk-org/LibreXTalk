---
name: idle
type: message
layer: engine
status: built
synonyms:
rules: IDL-1
compat: HyperCard, LiveCode, OpenXTalk
platforms: web, native app
---

# idle

Sent to the current card again and again while no script is running, every `the idleRate` milliseconds.

## Syntax

```syntax
on idle
  <statements>
end idle
```

## Description

It is sent only when a handler on the current card's message path would receive it, so a stack without an `idle` handler costs nothing (no message flooding). Not while `the lockMessages` is true.

The web page and the native app send it; `xt run` doesn't, as an `idle` handler would keep a run from ever finishing. For work at a set time, `send ... in` is often clearer.

## Examples

```xtalk
set the script of this card to "on idle; put the long time into field 1; end idle"
put the idleRate
```

```output
200
```

## Related

[`idleRate`](idleRate.property.md), [`idleTicks`](idleTicks.property.md), [`send`](send.command.md)
