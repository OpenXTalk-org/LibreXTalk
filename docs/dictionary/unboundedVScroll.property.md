---
name: unboundedVScroll
type: property
layer: object model
status: built
synonyms:
rules: GRP-9
compat: LiveCode, OpenXTalk
platforms: all
---

# unboundedVScroll

Whether a group can be scrolled past what it holds: false at first. Applies to: groups.

## Syntax

```syntax
the unboundedVScroll of <group>
set the unboundedVScroll of <group> to <value>
```

## Description

While it is true and the group's `vScrollbar` is false, a script may set the `vScroll` to any number, below 0 too, and what the group holds is drawn moved by that much. It is of use for content that slides in from outside, or that bounces at its end. When it is set to false again, or the scrollbar is shown, the group goes back to the nearest place where what it holds shows.

## Examples

```xtalk
create group "Items"
set the unboundedVScroll of group "Items" to true
set the vScroll of group "Items" to -50
put the vScroll of group "Items"
set the unboundedVScroll of group "Items" to false
put the vScroll of group "Items"
```

```output
-50
0
```

## Related

[`unboundedHScroll`](unboundedHScroll.property.md), [`vScroll`](vScroll.property.md), [`clipsToRect`](clipsToRect.property.md)
