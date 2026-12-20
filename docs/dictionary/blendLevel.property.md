---
name: blendLevel
type: property
layer: object model, backend
status: built
synonyms:
rules: PRT-19
compat: LiveCode, OpenXTalk
platforms: all
---

# blendLevel

How see-through a control, a group, or a stack's window is: 0 is solid, 100 is clear.

## Syntax

```syntax
the blendLevel of <object>
set the blendLevel of <object> to <number>
```

## Description

0 at first. The number is rounded, and kept from 0 to 100. A group's is for all that is in it. A clear control still gets mouse messages; hide it if it shouldn't.

A stack's is for its whole window, when it is drawn in the page; a system window of its own stays solid. A card has none yet.

## Examples

```xtalk
create graphic "Glass"
set the blendLevel of graphic "Glass" to 120
put the blendLevel of graphic "Glass"
set the blendLevel of graphic "Glass" to the blendLevel of graphic "Glass" - 40
put the blendLevel of graphic "Glass"
```

```output
100
60
```

## Related

[`ink`](ink.property.md), [`visible`](visible.property.md)
