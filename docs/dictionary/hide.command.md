---
name: hide
type: command
layer: object model
status: built
helpers: xtHideMenubar, xtHideGroups
synonyms:
rules: VFX-4, WIN-18, MHC-15, MNU-40, MHC-30
compat: HyperCard, LiveCode
platforms: all
---

# hide

Makes an object invisible.

## Syntax

```syntax
hide <object> [with [visual [effect]] <effect>]
hide card picture
hide background picture
hide picture of <card or background>
hide menubar
```

`hide card picture` and `hide background picture` set the [`showPict`](showPict.property.md) of this card or its background, as in HyperCard; `hide picture of card 3` of another (MHC-15). A card or background imported from HyperCard keeps its picture as an image that this shows or hides.

An effect after `with` is read and set aside for now: the object hides at once (VFX-4).

HyperCard's palettes, `hide scroll window`, `tool window` (or `tools`), `pattern window` (or `patterns`), `fatbits`, `message watcher`, and `variable watcher`, are read and do nothing but warn: libreXTalk has no such palettes, and the rest of the script still runs (WIN-18). The message box is not one of them.

`hide menubar` (or `hide the menubar`), from HyperCard 1.0, does nothing yet (MNU-40): in OpenXTalk it hides the menu bar on macOS only. It calls the standard library's `xtHideMenubar`, which a stack can handle.

`hide groups`, from HyperCard 2, does nothing yet (MHC-30), as [`show groups`](show.command.md) doesn't; a stack can handle `xtHideGroups`.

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

[`show`](show.command.md), [`visible`](visible.property.md), [`showPict`](showPict.property.md)
