---
name: flushEvents
type: function
layer: engine, backend
status: built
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

The event type is `all`, `mouseDown`, `mouseUp`, `keyDown`, `keyUp`, `autoKey`, `disk`, `activate`, `highLevel`, or `system`, as in OpenXTalk (EVT-24). Messages sent `in` a time aren't events: [`cancel`](cancel.command.md) them. A handler that takes a while can end with it, so that clicks made meanwhile don't run anything. The mouse and key types and `all` do something; the others are accepted and do nothing. A key dropped isn't typed into a field; what menus and fields do by themselves goes on. From MetaCard.

## Examples

```xtalk
get flushEvents("all")
put "[" & it & "]"
```

```output
[]
```
