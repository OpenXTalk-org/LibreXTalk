---
name: showName
type: property
layer: object model
status: built
synonyms:
rules: BTN-24
compat: HyperCard, LiveCode
platforms: all
---

# showName

Whether a button shows its label, or its name if it has none. An option menu and a combo box show the choice either way. Applies to: buttons.

## Syntax

```syntax
the showName of <object>
set the showName of <object> to <value>
```

## Examples

```xtalk
create button "B"
put the showName of button "B"
```

```output
true
```
