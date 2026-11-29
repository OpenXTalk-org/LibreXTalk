---
name: lock screen
type: command
layer: engine
status: built
synonyms: unlock screen
rules: SCR-1
compat: HyperCard, LiveCode
platforms: all
---

# lock screen

Holds back redrawing while a script changes many things, so the change shows all at once.

## Syntax

```syntax
lock screen
unlock screen [with visual effect <effect>]
```

## Description

The lock is released when the script finishes. A visual effect after `unlock screen` is drawn on the current card. The web page draws only when a script finishes, so for now this mainly sets `the lockScreen`.

## Examples

```xtalk
lock screen
put the lockScreen
unlock screen
put the lockScreen
```

```output
true
false
```

## Related

[`lockScreen`](lockScreen.property.md)
