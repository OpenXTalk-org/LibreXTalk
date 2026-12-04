---
name: clipboard
type: function
layer: object model
status: built
synonyms:
rules: CPY-3
compat: LiveCode
platforms: all
---

# clipboard

What kind of thing `paste` would put on the card.

## Syntax

```syntax
the clipboard
```

## Description

It is `objects` after objects were copied or cut, else `empty`.

## Examples

```xtalk
put the clipboard
```

```output
empty
```

## Related

[`copy`](copy.command.md), [`paste`](paste.command.md)
