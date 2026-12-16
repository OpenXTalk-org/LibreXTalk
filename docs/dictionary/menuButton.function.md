---
name: menuButton
type: function
layer: object model, backend
status: built
synonyms: menuObject
rules: MNU-31
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# menuButton

The name of the button that opened a stack as its menu.

## Syntax

```syntax
the menuButton
menuButton()
```

## Description

When several buttons have the same stack as their [`menuName`](menuName.property.md), a script in that stack uses `the menuButton` to find out which one was clicked. It is also the button whose script used [`popup`](popup.command.md), [`pulldown`](pulldown.command.md), or [`option`](option.command.md) with a stack; a menu opened by a card's or stack's script gives empty.

It is known from the menu's opening messages on, and stays as it is until the next menu opens.

## Examples

```xtalk
create stack "Sizes"
create stack "Main"
create button "Pen"
set the script of button "Pen" to "on mouseDown; popup stack " & quote & "Sizes" & quote & "; end mouseDown"
send "mouseDown" to button "Pen"
put the menuButton
```

```output
button "Pen"
```

## Related

[`menuName`](menuName.property.md), [`menuPick`](menuPick.message.md), [`popup`](popup.command.md)
