---
name: and
type: operator
layer: core syntax, engine
status: built
synonyms:
rules: EXP-13
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# and

True if both sides are true.

## Syntax

```syntax
<condition> and <condition>
```

## Description

If the left side is false the right side isn't evaluated, so `(x is a number) and (x > 0)` is safe even when x isn't a number (EXP-13), as OpenXTalk's Dictionary describes it ("short-circuit evaluation").

## Examples

```xtalk
put true and false
```

```output
false
```
