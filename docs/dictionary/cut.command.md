---
name: cut
type: command
layer: object model
status: built
synonyms:
rules: CPY-3
compat: LiveCode
platforms: all
---

# cut

Copies an object to the clipboard and deletes it.

## Syntax

```syntax
cut
cut <object>
```

## Description

Without an object, it cuts what is selected.

## Examples

```xtalk
create button "A"
cut button "A"
put the number of buttons && the clipboard
```

```output
0 objects
```

## Related

[`copy`](copy.command.md), [`paste`](paste.command.md)
