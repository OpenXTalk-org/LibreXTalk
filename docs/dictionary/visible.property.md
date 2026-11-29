---
name: visible
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# visible

Whether the object is shown. Applies to: stacks and controls.

## Syntax

```syntax
the visible of <object>
set the visible of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the visible of button "B" to false
put the visible of button "B"
```

```output
false
```

## Related

[`show`](show.command.md), [`hide`](hide.command.md)
