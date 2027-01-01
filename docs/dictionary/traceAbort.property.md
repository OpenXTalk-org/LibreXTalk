---
name: traceAbort
type: property
layer: engine
status: built
synonyms:
rules: DBG-9, DBG-14
compat: MetaCard, LiveCode
platforms: all
---

# traceAbort

Makes the next `traceReturn` end the paused script.

## Syntax

```syntax
set the traceAbort to <true or false>
the traceAbort
```

## Description

Set it to true, and then [`the traceReturn`](traceReturn.property.md): every running handler ends, also in a stack whose [`cantAbort`](cantAbort.property.md) is true. It is false again afterwards. The IDE can't turn debugging on yet; while it is off, this does nothing.

## Examples

```xtalk norun
set the traceAbort to true
set the traceReturn to true
```

## Related

[`traceReturn`](traceReturn.property.md)
