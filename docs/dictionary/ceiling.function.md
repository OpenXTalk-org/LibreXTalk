---
name: ceiling
type: function
layer: engine
status: built
synonyms: ceil
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# ceiling

The smallest whole number not below the number: `ceiling(4.99)` is 5, `ceiling(-6.3)` is -6.

## Syntax

```syntax
the ceiling of <number>
ceiling(<number>)
```

## Examples

```xtalk
put ceiling(33.567)
put ceil(-6.3)
```

```output
34
-6
```

## Related

[`floor`](floor.function.md), [`round`](round.function.md), [`trunc`](trunc.function.md)
