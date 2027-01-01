---
name: show
type: command
layer: object model
status: built
helpers: xtShowCards, xtShowMenubar, xtShowGroups
synonyms:
rules: VFX-4, WIN-18, MHC-15, SHC-1, MNU-40, MHC-30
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
show groups
```

`show card picture` and `show background picture` set the [`showPict`](showPict.property.md) of this card or its background, as in HyperCard; `show picture of card 3` of another (MHC-15). A card or background imported from HyperCard keeps its picture as an image that this shows or hides.

An effect after `with` is read and set aside for now: the object shows at once (VFX-4).

HyperCard's palettes, `show scroll window`, `tool window` (or `tools`), `pattern window` (or `patterns`), `fatbits`, `message watcher`, and `variable watcher`, are read and do nothing but warn: libreXTalk has no such palettes, and the rest of the script still runs (WIN-18). The message box is not one of them.

`show all cards` goes to each card of the stack in turn, ending back on this one; `show 15 cards` goes to the next card 15 times (0 does nothing); `show marked cards` goes to each marked card once (SHC-1, HyperCard 1.0 and 2.0). Each card gets its closeCard and openCard, as with `go`, and is shown for a tick. Checked against OXT-Beyond 9.7.1 on 2026-12-24, whose Dictionary says `show 15 cards` starts with this card; the engine moves 15 times, and libreXTalk does the same. The standard library's `xtShowCards` does it, and a stack can handle it.
`show menubar` (or `show the menubar`), from HyperCard 1.0, does nothing yet (MNU-40): in OpenXTalk it shows the menu bar on macOS only. It calls the standard library's `xtShowMenubar`, which a stack can handle.

`show groups`, from HyperCard 2, draws a gray line under grouped text there. Here it does nothing yet (MHC-30), so stacks that call it run; a stack can handle `xtShowGroups`.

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
