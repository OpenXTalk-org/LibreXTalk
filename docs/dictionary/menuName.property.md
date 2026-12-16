---
name: menuName
type: property
layer: object model, backend
status: built
synonyms:
helpers: xtStackMenu, xtOpenStackMenu, xtOpenMenu, xtPlaceMenu, xtMenuPicked, xtControlRect, xtMenuOpener, xtMenuButton, xtMenuPlace
rules: MNU-28
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# menuName

The stack a menu button opens as its menu, in place of its text: brushes, line sizes, colors, or anything else on a card. Applies to: buttons.

## Syntax

```syntax
the menuName of <object>
set the menuName of <object> to <value>
```

## Description

The button's `menuMode` says where the stack opens: `pulldown` (below the button), `option` (over it), or `popup` (at the mouse). Empty, as at first, the button's text is its menu.

A click on a button, image or graphic in the stack chooses it. The menu closes, the item gets `mouseUp`, and the menu button gets `menuPick` with the item's label, or its name if it has no label. A button with no `menuPick` handler gets `mouseUp`. With `menuMode` `option`, the button's label becomes the choice. Escape or a click elsewhere chooses nothing.

## Examples

```xtalk
create stack "Brushes"
create button "Round"
create button "Square"
close stack "Brushes"
create stack "Paint"
create button "Brush"
set the style of button "Brush" to "menu"
set the menuName of button "Brush" to "Brushes"
set the script of button "Brush" to "on menuPick pItem; put pItem; end menuPick"
put the menuName of button "Brush"
```

```output
Brushes
```

## Related

[`menuMode`](menuMode.property.md), [`tearOff`](tearOff.property.md), [`popup`](popup.command.md), [`menuPick`](menuPick.message.md)
