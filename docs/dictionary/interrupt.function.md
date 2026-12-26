---
name: interrupt
type: function
layer: engine
status: built
synonyms:
rules: INT-1 to INT-3
compat: LiveCode, OpenXTalk
platforms: all
---

# interrupt

Whether the person tried to stop the running script, which may not be stopped.

## Syntax

```syntax
the interrupt
interrupt()
```

## Description

True once Command-period (Control-period or Control-Break off a Mac) is pressed while [`the allowInterrupts`](allowInterrupts.property.md) is false, or a handler is running in a stack whose [`cantAbort`](cantAbort.property.md) is true. A long handler can look at it now and then, tidy up, and exit. It is false again when every handler has finished.

## Examples

```xtalk
set the allowInterrupts to false
repeat with i = 1 to 3
  if the interrupt then exit repeat
end repeat
set the allowInterrupts to true
put i && the interrupt
```

```output
4 false
```

## Related

[`allowInterrupts`](allowInterrupts.property.md), [`cantAbort`](cantAbort.property.md)
