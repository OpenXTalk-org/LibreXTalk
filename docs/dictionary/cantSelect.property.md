---
name: cantSelect
type: property
layer: object model
status: built
synonyms:
rules: EDM-3
compat: LiveCode
platforms: all
---

# cantSelect

Whether the pointer tool uses an object instead of selecting it.

## Syntax

```syntax
set the cantSelect of <object> to <true or false>
```

## Description

False at first. For a group or a card it counts for everything in it. Scripts can still select the object. Applies to: controls, cards.

## Examples

```xtalk
create button "OK"
put the cantSelect of button "OK"
set the cantSelect of button "OK" to true
put the cantSelect of button "OK"
```

```output
false
true
```

## Related

[`cantModify`](cantModify.property.md), [`choose`](choose.command.md)
