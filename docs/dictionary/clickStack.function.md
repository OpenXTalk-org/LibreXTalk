---
name: clickStack
type: function
layer: engine
status: built
synonyms:
rules: EVT-14
compat: LiveCode, OpenXTalk
platforms: all
---

# clickStack

The long name of the stack the person last clicked in, or empty before any click.

## Syntax

```syntax
the clickStack
clickStack()
```

## Description

Only a click in a stack's own area counts, not one on its title bar. With [`clickField`](clickLine.function.md) and [`clickLoc`](clickLoc.function.md) it says where a click landed; [`controlAtLoc`](controlAtLoc.function.md) says which control is there.

## Examples

```xtalk
create stack "Clicked"
go stack "Clicked"
click at 10,10
put the clickStack
```

```output
stack "Clicked"
```

## Related

[`mouseControl`](mouseControl.function.md), [`clickLoc`](clickLoc.function.md)
