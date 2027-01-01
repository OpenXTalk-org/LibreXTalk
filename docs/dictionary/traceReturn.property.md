---
name: traceReturn
type: property
layer: engine
status: built
synonyms:
rules: DBG-7, DBG-14
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# traceReturn

Lets a paused script go on.

## Syntax

```syntax
set the traceReturn to true
set the traceReturn to "into" | "over" | "out"
the traceReturn
```

## Description

`true` goes on to the next breakpoint; while [`the traceStack`](traceStack.property.md) names a stack, only to the next line; and with [`the traceAbort`](traceAbort.property.md) true, it ends the script. The script goes on once the handler that set this has ended.

libreXTalk also takes the kind of step: `into` stops at the next line in any handler, `over` at the next line of this one, and `out` when back in the handler that called it. The IDE can't turn debugging on yet; while it is off, this does nothing.

## Examples

```xtalk norun
on mouseUp
  set the traceReturn to "over"
end mouseUp
```

## Related

[`traceStack`](traceStack.property.md), [`traceAbort`](traceAbort.property.md), [`breakpoints`](breakpoints.property.md)
