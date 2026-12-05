---
name: hide
type: command
layer: object model
status: built
synonyms:
rules: VFX-4, WIN-18
compat: HyperCard, LiveCode
platforms: all
---

# hide

Makes an object invisible.

## Syntax

```syntax
hide <object> [with [visual [effect]] <effect>]
```

An effect after `with` is read and set aside for now: the object hides at once (VFX-4).

HyperCard's palettes, `hide scroll window`, `tool window` (or `tools`), `pattern window` (or `patterns`), `fatbits`, `message watcher`, and `variable watcher`, are read and do nothing but warn: libreXTalk has no such palettes, and the rest of the script still runs (WIN-18). The message box is not one of them.

## Examples

```xtalk
create button "B"
hide button "B"
put the visible of button "B"
```

```output
false
```

## Related

[`show`](show.command.md), [`visible`](visible.property.md)
