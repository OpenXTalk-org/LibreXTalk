---
name: combine
type: command
layer: engine
status: built
synonyms:
rules: ARR-11
compat: LiveCode
platforms: all
---

# combine

Joins an array back into text, the reverse of split.

## Syntax

```syntax
combine <container> by | using | with <delimiter>
combine <container> by <delimiter> and <delimiter>
```

## Description

Elements are joined in key order.

## Examples

```xtalk
put ["a", "b", "c"] into t
combine t by "-"
put t
```

```output
a-b-c
```

## Related

[`split`](split.command.md)
