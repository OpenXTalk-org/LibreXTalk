---
name: clone
type: command
layer: object model
status: built
synonyms:
rules: CPY-1
compat: LiveCode
platforms: all
---

# clone

Makes a copy of an object.

## Syntax

```syntax
clone [invisible] <object>
clone [invisible] <object> as <name>
```

## Description

A control's copy is 32 pixels below and to the right of it. A card's copy comes after the current card, and is shown. A stack's copy is named `Copy of` and its name, and is opened. `it` is the new object.

## Examples

```xtalk
create button "A"
clone button "A" as "B"
put the short name of it && the number of buttons
```

```output
B 2
```

## Related

[`copy`](copy.command.md)
