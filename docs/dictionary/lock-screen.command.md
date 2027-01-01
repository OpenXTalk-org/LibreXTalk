---
name: lock screen
type: command
layer: engine
status: built
synonyms: unlock screen
rules: SCR-1, LCK-4, VFX-16
compat: HyperCard, LiveCode
platforms: all
---

# lock screen

Holds back redrawing while a script changes many things, so the change shows all at once.

## Syntax

```syntax
lock screen [for visual effect [in rect <rect>]]
unlock screen [with visual effect <effect>]
```

## Description

The lock is released when the script finishes. Locks are counted: a handler that locks and unlocks the screen leaves the lock of the script that called it on (LCK-4). A visual effect after `unlock screen` is drawn on the current card. The web page draws only when a script finishes, so for now this mainly sets `the lockScreen`.

With `for visual effect in rect`, the effect of the `unlock screen` that follows plays in that part of the card only, as for one page of a calendar sliding in (VFX-16): `lock screen for visual effect in rect the rect of group "Month"`.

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
