---
name: popup
type: command
layer: object model, backend
status: built
synonyms:
rules: MNU-28, MNU-30
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# popup

Opens a stack, or a button's text, as a menu, at the mouse, or at a point of the card.

## Syntax

```syntax
popup stack <stack>
popup stack <stack> at <point>
popup button <button>
popup button <button> at <point>
```

## Description

`popup button` shows the lines of the button's `text` as a menu. The button can be hidden, or in another stack. The script doesn't wait: the button gets [`menuPick`](menuPick.message.md) when an item is chosen, and nothing when none is.

With `popup stack`, the script waits until the menu closes. `the result` is then the label of the item clicked, or its name if it has no label, and empty if nothing was chosen. The item gets `mouseUp` when the script has gone on.

Under the `xt` command line there are no windows, so the script doesn't wait.

## Examples

```xtalk
create stack "Sizes"
create button "Thin"
create stack "Main"
popup stack "Sizes" at 40, 60
put the mode of stack "Sizes" && the short name of this stack
```

```output
popup Main
```

## Related

[`menuName`](menuName.property.md), [`pulldown`](pulldown.command.md), [`option`](option.command.md), [`modal`](modal.command.md)
