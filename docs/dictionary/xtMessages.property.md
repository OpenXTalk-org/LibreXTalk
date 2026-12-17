---
name: xtMessages
type: property
layer: object model
status: built
synonyms:
rules: PRT-16
compat:
platforms: all
---

# xtMessages

The messages an object's kind receives, one a line, for an IDE. Read-only.

## Syntax

```syntax
the xtMessages of <object>
```

## Description

The list comes from the `messages` lines of the part definitions in the standard library and in scripts. A control or a card has the generic part's (the mouse, keys, dragging, focus) first, then its own kind's; an object of a scripted kind adds those the kind declares, and those of the kinds it extends. A message the list doesn't name can still be sent to the object with `send`; the list is what the engine and the page send by themselves. From OpenXTalk's Dictionary, where each message says what it is sent to.

## Examples

```xtalk
create field "Notes"
create button "Go"
put ("returnInField" is among the lines of the xtMessages of field "Notes") && ("returnInField" is among the lines of the xtMessages of button "Go")
```

```output
true false
```

## Related

[`part`](part.control.md), [`xtPropertyInfo`](xtPropertyInfo.property.md)
