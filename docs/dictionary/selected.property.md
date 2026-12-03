---
name: selected
type: property
layer: object model, backend
status: built
synonyms:
rules: SEL-8
compat: LiveCode
platforms: all
---

# selected

Whether an object is selected. Setting it leaves the other selected objects as they are. It isn't saved with the stack. Applies to: every control.

## Syntax

```syntax
the selected of <object>
set the selected of <object> to true | false
```

## Examples

```xtalk
create button "OK"
select button "OK"
put the selected of button "OK"
set the selected of button "OK" to false
put the selectedObject is empty
```

```output
true
true
```

## Related

[`select`](select.command.md), [`selectedObject`](selectedObject.function.md)
