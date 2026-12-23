---
name: floor
type: function
layer: engine
status: built
synonyms: 
rules: NUM-14
compat: LiveCode, OpenXTalk
platforms: all
---

# floor

The largest whole number not above the number: `floor(2.9)` is 2, `floor(-6.3)` is -7.

## Syntax

```syntax
the floor of <number>
floor(<number>)
```

## Examples

```xtalk
put the floor of 2.9
put floor(-6.3)
```

```output
2
-7
```

## Related

[`ceiling`](ceiling.function.md), [`round`](round.function.md), [`trunc`](trunc.function.md)
