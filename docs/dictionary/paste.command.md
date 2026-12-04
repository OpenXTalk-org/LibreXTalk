---
name: paste
type: command
layer: object model
status: built
synonyms:
rules: CPY-3
compat: LiveCode
platforms: all
---

# paste

Puts copies of the objects on the clipboard on the current card.

## Syntax

```syntax
paste
```

## Description

Controls go where they were on their own card, and are selected. A card goes after the current card, and is shown.

## Examples

```xtalk
create button "A"
copy button "A"
paste
put the number of buttons
```

```output
2
```

## Related

[`copy`](copy.command.md), [`cut`](cut.command.md)
