---
name: click
type: command
layer: object model
status: built
synonyms:
rules: EVT-7, EVT-23
compat: HyperCard, LiveCode
platforms: all
---

# click

Clicks at a point on the current card, as if the person had.

## Syntax

```syntax
click at <point> [with <key> [, <key>]]
```

## Description

The point is card-relative, `x,y`. With the browse tool, the topmost visible part there (or the card, if none) gets `mouseDown` and then `mouseUp`; `the clickLoc` is the point. An autoHilite checkbox or radio button changes its hilite first, as a real click does. An unlocked field gets no messages, as in HyperCard, where the click places the insertion point. With any other tool the click is only recorded (EVT-7).

The keys after `with` (`shiftKey`, `optionKey`, `commandKey`, `controlKey`) are held down while the click's handlers run, so `the shiftKey` is `down` there, and come back up afterwards.

`click` alone, without `at`, is still a message to a handler named `click`.

## Examples

```xtalk
on mouseUp
  put "clicked" && the short name of the target
end mouseUp
create button "OK"
set the rect of button "OK" to 10,10,90,40
click at 20,20
```

```output
clicked OK
```

## Related

[`drag`](drag.command.md), [`clickLoc`](clickLoc.function.md), [`mouseUp`](mouseUp.message.md)

Over a field, `click at` sets `the clickLine`, `clickText`, `clickChunk`, `clickChar`, and `clickCharChunk` as a person's click would, from the engine's estimate of where the text lies (EVT-23); a list field also chooses the line clicked and gets `selectionChanged`. In proportional fonts the estimate can be a character or two off.
