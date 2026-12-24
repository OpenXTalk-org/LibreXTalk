---
name: lockScreen
type: property
layer: engine
status: built
synonyms:
rules: SCR-1, LCK-3
compat: HyperCard, LiveCode
platforms: all
---

# lockScreen

Whether the screen is locked by `lock screen`.

## Syntax

```syntax
the lockScreen
set the lockScreen to true | false
```

## Description

Setting it is the same as `lock screen` or `unlock screen` (LCK-3), as HyperCard stacks often write it.

## Examples

```xtalk
put the lockScreen
set the lockScreen to true
put the lockScreen
```

```output
false
true
```

## Related

[`lock screen`](lock-screen.command.md)
