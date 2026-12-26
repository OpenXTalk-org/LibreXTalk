---
name: clipsToRect
type: property
layer: object model
status: built
synonyms:
rules: GRP-7
compat: LiveCode, OpenXTalk
platforms: all
---

# clipsToRect

Whether a group keeps the rect it is given and cuts off what reaches past it: false at first. Applies to: groups.

## Syntax

```syntax
the clipsToRect of <group>
set the clipsToRect of <group> to <value>
```

## Description

A group otherwise fits what it shows, each time one of its controls moves, changes size, or is hidden. `lockLocation` also keeps the rect, and the group can then not be dragged. Set `clipsToRect` back to false and the group fits its controls again.

## Examples

```xtalk
create button "A"
set the rect of button "A" to 20,20,60,40
create button "B"
set the rect of button "B" to 100,20,160,40
group button "A" and button "B"
set the clipsToRect of group 1 to true
set the right of button "B" to 400
put the rect of group 1
set the clipsToRect of group 1 to false
put the rect of group 1
```

```output
16,16,164,44
16,16,404,44
```

## Related

[`boundingRect`](boundingRect.property.md), [`lockLocation`](lockLocation.property.md), [`margins`](margins.property.md)
