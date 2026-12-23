---
name: show
type: command
layer: object model
status: built
synonyms:
rules: VFX-4, WIN-18, MHC-15
compat: HyperCard, LiveCode
platforms: all
---

# show

Makes an object visible.

## Syntax

```syntax
show <object> [with [visual [effect]] <effect>]
show card picture
show background picture
show picture of <card or background>
```

`show card picture` and `show background picture` set the [`showPict`](showPict.property.md) of this card or its background, as in HyperCard; `show picture of card 3` of another (MHC-15). A card or background imported from HyperCard keeps its picture as an image that this shows or hides.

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

[`hide`](hide.command.md), [`visible`](visible.property.md), [`showPict`](showPict.property.md)
