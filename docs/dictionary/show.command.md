---
name: show
type: command
layer: object model
status: built
synonyms:
rules: VFX-4
compat: HyperCard, LiveCode
platforms: all
---

# show

Makes an object visible.

## Syntax

```syntax
show <object> [with [visual [effect]] <effect>]
```

An effect after `with` is read and set aside for now: the object shows at once (VFX-4).

## Examples

```xtalk
create button "B"
hide button "B"
show button "B"
put the visible of button "B"
```

```output
true
```

## Related

[`hide`](hide.command.md), [`visible`](visible.property.md)
