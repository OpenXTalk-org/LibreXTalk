---
name: unboundedHScroll
type: property
layer: object model
status: built
synonyms:
rules: GRP-9
compat: LiveCode, OpenXTalk
platforms: all
---

# unboundedHScroll

Whether a group can be scrolled past what it holds: false at first. Applies to: groups.

## Syntax

```syntax
the unboundedHScroll of <group>
set the unboundedHScroll of <group> to <value>
```

## Description

While it is true and the group's `hScrollbar` is false, a script may set the `hScroll` to any number, below 0 too, and what the group holds is drawn moved by that much. It is of use for content that slides in from outside, or that bounces at its end. When it is set to false again, or the scrollbar is shown, the group goes back to the nearest place where what it holds shows.

## Examples

```xtalk
create group "Items"
set the unboundedHScroll of group "Items" to true
set the hScroll of group "Items" to -50
put the hScroll of group "Items"
set the unboundedHScroll of group "Items" to false
put the hScroll of group "Items"
```

```output
-50
0
```

## Related

[`unboundedVScroll`](unboundedVScroll.property.md), [`vScroll`](vScroll.property.md), [`clipsToRect`](clipsToRect.property.md)
