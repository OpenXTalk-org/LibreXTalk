---
name: traceStack
type: property
layer: engine
status: built
synonyms:
rules: DBG-14
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# traceStack

The stack being followed line by line.

## Syntax

```syntax
set the traceStack to <name>
the traceStack
```

## Description

While it isn't empty, [`the traceReturn`](traceReturn.property.md) goes only to the next line that runs, in any handler, not to the next breakpoint. The IDE can't turn debugging on yet; while it is off, this does nothing.

## Examples

```xtalk norun
set the traceStack to "My Stack"
set the traceReturn to true
```

## Related

[`traceReturn`](traceReturn.property.md), [`breakpoints`](breakpoints.property.md)
