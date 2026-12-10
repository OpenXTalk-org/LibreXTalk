---
name: lockMessages
type: property
layer: engine
status: built
synonyms:
rules: LCK-1, LCK-2, PRP-12
compat: HyperCard, LiveCode
platforms: all
---

# lockMessages

Whether the engine's own system messages are held back (LCK-1). The same as `lock messages` and `unlock messages`.

## Syntax

```syntax
the lockMessages
set the lockMessages to true|false
```

## Description

False at the start, and false again when the script ends. While it is true, custom properties are read and set without their getProp and setProp handlers (PRP-12); a part definition's handlers for its own declared properties still run. `the lockMoves`, `the lockRecent`, `the lockMenus`, `the lockColorMap`, `the lockClipboard`, and `the lockErrorDialogs` are remembered in the same way but change nothing yet (LCK-2).

## Examples

```xtalk
set the lockMessages to true
put the lockMessages
set the lockMessages to false
put the lockMessages
```

```output
true
false
```

## Related

[`lock messages`](lock-messages.command.md)
