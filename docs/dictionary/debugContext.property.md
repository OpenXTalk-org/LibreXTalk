---
name: debugContext
type: property
layer: engine
status: built
synonyms:
rules: DBG-13
compat: MetaCard, LiveCode
platforms: all
---

# debugContext

Which handler of a paused script `debugDo` runs in.

## Syntax

```syntax
set the debugContext to <line or its number>
the debugContext
```

## Description

A line of [`the executionContexts`](executionContexts.function.md), or its number. Empty, as it is each time a script pauses, means the handler that is paused. The IDE can't turn debugging on yet; while it is off, this does nothing.

## Examples

```xtalk norun
set the debugContext to line 1 of the executionContexts
debugDo "put the localNames into field 1 of stack \"Watcher\""
```

## Related

[`debugDo`](debugDo.command.md), [`executionContexts`](executionContexts.function.md)
