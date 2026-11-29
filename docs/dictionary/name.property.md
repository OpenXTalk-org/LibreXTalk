---
name: name
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# name

The object's name. Not unique: the first match wins, ignoring case. Applies to: every object.

## Syntax

```syntax
the name of <object>
set the name of <object> to <value>
```

## Examples

```xtalk
create button "OK"
set the name of button "OK" to "Cancel"
put the name of button 1
```

```output
Cancel
```
