---
name: boundingRect
type: property
layer: object model
status: built
synonyms:
rules: GRP-7
compat: LiveCode, OpenXTalk
platforms: all
---

# boundingRect

A rect a group keeps to, whatever it holds: empty at first. Applies to: groups.

## Syntax

```syntax
the boundingRect of <group>
set the boundingRect of <group> to <value>
```

## Description

While it holds four numbers, that is the group's rect, and what reaches past it is cut off. It moves with the group. Set it to empty and the group fits its controls again. It does nothing while the `lockLocation` or `clipsToRect` of the group is true.

## Examples

```xtalk
create button "A"
set the rect of button "A" to 20,20,60,40
create button "B"
set the rect of button "B" to 100,20,160,40
group button "A" and button "B"
set the boundingRect of group 1 to 0,0,200,100
put the rect of group 1
```

```output
0,0,200,100
```

## Related

[`clipsToRect`](clipsToRect.property.md), [`lockLocation`](lockLocation.property.md)
