---
name: show
type: command
layer: object model
status: built
helpers: xtShowCards, xtShowMenubar
synonyms:
rules: VFX-4, WIN-18, MHC-15, SHC-1, MNU-40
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
show all cards
show marked cards
show <number> cards
show menubar
```

`show card picture` and `show background picture` set the [`showPict`](showPict.property.md) of this card or its background, as in HyperCard; `show picture of card 3` of another (MHC-15). A card or background imported from HyperCard keeps its picture as an image that this shows or hides.

An effect after `with` is read and set aside for now: the object shows at once (VFX-4).

HyperCard's palettes, `show scroll window`, `tool window` (or `tools`), `pattern window` (or `patterns`), `fatbits`, `message watcher`, and `variable watcher`, are read and do nothing but warn: libreXTalk has no such palettes, and the rest of the script still runs (WIN-18). The message box is not one of them.

`show all cards` flips through every card of the stack, starting and ending on this one; `show 15 cards` shows that many, starting with this one (0 shows none); `show marked cards` the marked ones (SHC-1, HyperCard 1.0 and 2.0, as OpenXTalk's Dictionary gives them). Each is shown for a tick. Provisional: the cards' open and close messages are held back meanwhile. The standard library's `xtShowCards` does it, and a stack can handle it.
`show menubar` (or `show the menubar`), from HyperCard 1.0, does nothing yet (MNU-40): in OpenXTalk it shows the menu bar on macOS only. It calls the standard library's `xtShowMenubar`, which a stack can handle.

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
