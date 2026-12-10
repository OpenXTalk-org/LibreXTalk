---
name: xtIdeStack
type: function
layer: standard library
category: ide
status: built
synonyms:
rules: WIN-35
compat:
platforms: all
---

# xtIdeStack

Whether a stack is one of the web IDE's own, by its name: the Message Box, the Tools palette, or the Dictionary.

## Syntax

```syntax
xtIdeStack(<stackName>)
```

## Description

The Windows menu ([`xtWindowMenu`](xtWindowMenu.function.md)) lists these in a section of their own. It goes by name, so a person's own stack named "Tools" counts as the IDE's here.

## Examples

```xtalk
put xtIdeStack("Message Box") && xtIdeStack("Notes")
```

```output
true false
```

## Related

[`xtWindowMenu`](xtWindowMenu.function.md)
