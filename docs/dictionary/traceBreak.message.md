---
name: traceBreak
type: message
layer: standard library
category: ide
status: built
synonyms: xtDebugPickHandler, xtDebugChange
rules: DBG-15, DBG-16
compat: MetaCard
platforms: all
---

# traceBreak

Says that a script has paused, so a debugger can show it.

## Syntax

```syntax
on traceBreak <handler>, <line>, <object>, <behavior>
```

## Description

Sent at each breakpoint and after each step, to the debugger's own stack, never to the paused script's. The object is the one whose handler runs, as its long id; the behavior is the object whose script it is in, or empty.

The standard library's handler opens the script at that line and shows the Debugger palette. For a debugger of your own, give the stack "Debugger" a script with `traceBreak` and [`traceDone`](traceDone.message.md). It reads [`the executionContexts`](executionContexts.function.md), looks into a handler with [`debugDo`](debugDo.command.md), and lets the script go on with [`the traceReturn`](traceReturn.property.md). The other handlers here are the palette's: a click on a handler, and a new value for a variable.

## Examples

```xtalk norun
on traceBreak pHandler, pLine
  put pHandler && "stopped before line" && pLine into field "Where"
end traceBreak
```

## Related

[`traceDone`](traceDone.message.md), [`breakpoint`](breakpoint.command.md), [`traceReturn`](traceReturn.property.md)
