---
name: hide
type: command
layer: object model
status: built
synonyms:
rules: VFX-4
compat: HyperCard, LiveCode
platforms: all
---

# hide

Makes an object invisible.

## Syntax

```syntax
hide <object> [with [visual [effect]] <effect>]
```

An effect after `with` is read and set aside for now: the object hides at once (VFX-4).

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
