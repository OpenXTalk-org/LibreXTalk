---
name: option
type: command
layer: object model, backend
status: built
synonyms:
rules: MNU-28
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# option

Opens a stack as a menu, over the middle of the control the script is running for, or at a point of the card.

## Syntax

```syntax
option stack <stack>
option stack <stack> at <point>
```

## Description

The script waits until the menu closes. `the result` is then the label of the item clicked, or its name if it has no label, and empty if nothing was chosen. The item gets `mouseUp` when the script has gone on.

Under the `xt` command line there are no windows, so the script doesn't wait.

## Examples

```xtalk
create stack "Sizes"
create button "Thin"
create stack "Main"
option stack "Sizes" at 40, 60
put the mode of stack "Sizes" && the short name of this stack
```

```output
option Main
```

## Related

[`menuName`](menuName.property.md), [`popup`](popup.command.md), [`pulldown`](pulldown.command.md), [`modal`](modal.command.md)
