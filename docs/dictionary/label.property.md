---
name: label
type: property
layer: object model
status: built
synonyms: title
rules:
compat: HyperCard, LiveCode
platforms: all
---

# label

The text a button shows instead of its name; an option menu's choice. Applies to: buttons.

## Syntax

```syntax
the label of <object>
set the label of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the label of button "B" to "Press"
put the label of button "B"
```

```output
Press
```
