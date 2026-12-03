---
name: selectedObject
type: function
layer: engine, backend
status: built
synonyms: selectedObjects
rules: SEL-8
compat: LiveCode
platforms: all
---

# selectedObject

The selected objects, as references, one a line, in the order they were selected. Empty when no object is selected. Selected text is [`selectedText`](selectedText.function.md).

## Syntax

```syntax
the selectedObject
the selectedObjects
```

## Examples

```xtalk
create button "OK"
create button "Cancel"
select button "OK" and button "Cancel"
repeat for each line tButton in the selectedObjects
  put the name of tButton
end repeat
```

```output
button "OK"
button "Cancel"
```

## Related

[`select`](select.command.md), [`selected`](selected.property.md), [`selectedObjectChanged`](selectedObjectChanged.message.md)
