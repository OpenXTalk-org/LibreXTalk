---
name: controlAtLoc
type: function
layer: engine
status: built
synonyms:
rules: EVT-15, WIN-39, IMG-4, SCL-7
compat: LiveCode, OpenXTalk
platforms: all
---

# controlAtLoc

The control at a point on the current card, as `control 3`, or empty when there is none.

## Syntax

```syntax
controlAtLoc(<point>)
```

## Description

The point is in the card's own coordinates, as `the clickLoc` and `the mouseLoc` are. The number is the control's layer among the card's controls, so `the name of controlAtLoc(the clickLoc)` names what was clicked; the innermost control counts, not the group around it. Where controls overlap, the topmost one counts, as in OXT-Beyond (observed 2026-12-17). Its screen form is [`controlAtScreenLoc`](controlAtScreenLoc.function.md).

An image's fully transparent pixels don't count: the point belongs to what is under the image, as in OpenXTalk (IMG-4).

In a scrolled group, the control that shows at the point counts, and nothing that is scrolled out of the group's rect (SCL-7).

## Examples

```xtalk
create stack "Where"
go stack "Where"
create button "Here"
set the rect of button "Here" to 10,10,90,40
put the short name of controlAtLoc("20,20")
```

```output
Here
```

## Related

[`mouseControl`](mouseControl.function.md), [`clickStack`](clickStack.function.md)
