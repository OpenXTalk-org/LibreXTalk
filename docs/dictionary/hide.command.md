---
name: hide
type: command
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# hide

Makes an object invisible.

## Syntax

```syntax
hide <object>
```

## Examples

```xtalk
create button "B"
hide button "B"
put the visible of button "B"
```

```output
false
```

## Related

[`show`](show.command.md), [`visible`](visible.property.md)
