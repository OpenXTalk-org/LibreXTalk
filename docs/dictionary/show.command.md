---
name: show
type: command
layer: object model
status: built
synonyms:
rules: VFX-4, WIN-18
compat: HyperCard, LiveCode
platforms: all
---

# show

Makes an object visible.

## Syntax

```syntax
show <object> [with [visual [effect]] <effect>]
```

An effect after `with` is read and set aside for now: the object shows at once (VFX-4).

HyperCard's palettes, `show scroll window`, `tool window` (or `tools`), `pattern window` (or `patterns`), `fatbits`, `message watcher`, and `variable watcher`, are read and do nothing but warn: libreXTalk has no such palettes, and the rest of the script still runs (WIN-18). The message box is not one of them.

## Examples

```xtalk
create button "B"
hide button "B"
show button "B"
put the visible of button "B"
```

```output
true
```

## Related

[`hide`](hide.command.md), [`visible`](visible.property.md)
