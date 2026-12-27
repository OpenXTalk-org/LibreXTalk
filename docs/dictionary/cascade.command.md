---
name: cascade
type: command
layer: object model, backend
status: built
synonyms:
rules: MNU-50
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# cascade

Opens a stack as a menu, beside the control the script is running for, as a submenu opens; or at a point of the card.

## Syntax

```syntax
cascade stack <stack>
cascade stack <stack> at <point>
```

## Description

It opens at the control's right, or its left where there is no room. The rest is as for [`pulldown`](pulldown.command.md): the script waits, and `the result` is the choice. A menu button whose `menuMode` is `cascade` opens the stack its [`menuName`](menuName.property.md) names the same way.

## Examples

```xtalk
create stack "Sizes"
create button "Thin"
create stack "Main"
cascade stack "Sizes" at 40, 60
put the mode of stack "Sizes"
```

```output
7
```

## Related

[`pulldown`](pulldown.command.md), [`popup`](popup.command.md), [`option`](option.command.md)
