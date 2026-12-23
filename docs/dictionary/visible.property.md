---
name: visible
type: property
layer: object model
status: built
synonyms:
rules: EFF-5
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

`the effective visible` is false when the object or a group it is in is hidden ([`effective`](effective.keyword.md)).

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
