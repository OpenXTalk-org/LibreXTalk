---
name: selectedObjectChanged
type: message
layer: object model
status: built
synonyms:
rules: SEL-8
compat: LiveCode
platforms: all
---

# selectedObjectChanged

Sent to the current card when other objects are selected than before, unless messages are locked.

## Syntax

```syntax
on selectedObjectChanged
```

## Examples

```xtalk
create button "OK"
set the script of this card to "on selectedObjectChanged; put the name of the selectedObject; end selectedObjectChanged"
select button "OK"
```

```output
button "OK"
```

## Related

[`select`](select.command.md), [`selectedObject`](selectedObject.function.md)
