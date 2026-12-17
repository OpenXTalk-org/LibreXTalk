---
name: cut
type: command
layer: object model
status: built
synonyms:
rules: CPY-3, CPY-12
compat: LiveCode
platforms: all
---

# cut

Copies an object to the clipboard and deletes it.

## Syntax

```syntax
cut
cut <object>
cut <chunk> of <container>
```

## Description

`cut char 1 to 4 of field "F"`: the chunk's text goes on the clipboard, and the chunk is deleted (CPY-12).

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
