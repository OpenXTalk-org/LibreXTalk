---
name: flushEvents
type: function
layer: standard library
status: partial
synonyms: 
rules: EVT-24
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# flushEvents

Clears clicks and keys that have come but not been handled yet, so they don't run handlers; always returns empty.

## Syntax

```syntax
flushEvents(<eventType>)
```

## Description

The event type is `all`, `mouseDown`, `mouseUp`, `keyDown`, `keyUp`, `autoKey`, `disk`, `activate`, `highLevel`, or `system`, as in OpenXTalk (EVT-24). Messages sent `in` a time aren't events: [`cancel`](cancel.command.md) them. Partial: on the page, events wait their turn and aren't dropped yet, so it only returns empty. It is in the standard library. From MetaCard.

## Examples

```xtalk
get flushEvents("all")
put "[" & it & "]"
```

```output
[]
```
