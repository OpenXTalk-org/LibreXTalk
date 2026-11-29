---
name: next repeat
type: control
layer: core syntax
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# next repeat

Skips the rest of this turn of a repeat loop and starts the next one.

## Syntax

```syntax
next repeat
```

## Examples

```xtalk
repeat with i = 1 to 4
  if i is 2 then next repeat
  put i
end repeat
```

```output
1
3
4
```

## Related

[`repeat`](repeat.control.md), [`exit`](exit.command.md)
