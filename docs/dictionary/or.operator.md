---
name: or
type: operator
layer: core syntax, engine
status: built
synonyms:
rules: EXP-13
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# or

True if either side is true.

## Syntax

```syntax
<condition> or <condition>
```

## Description

If the left side is true the right side isn't evaluated (EXP-13), as OpenXTalk's Dictionary describes it ("short-circuit evaluation").

## Examples

```xtalk
put true or false
```

```output
true
```
