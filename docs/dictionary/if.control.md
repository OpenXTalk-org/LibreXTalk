---
name: if
type: control
layer: core syntax
status: built
synonyms:
rules: CTL-7
compat: HyperCard, LiveCode
platforms: all
---

# if

Runs statements only when a condition is true.

## Syntax

```syntax
if <condition> then <statement> [else <statement>]
if <condition> then
  <statements>
[else if <condition> then
  <statements>]
[else
  <statements>]
end if
```

## Description

The one-line form may have its `else` on the next line, as in HyperTalk.

## Examples

```xtalk
put 5 into n
if n > 3 then put "big" else put "small"
if n is 5 then
  put "five"
else
  put "other"
end if
if n < 0 then put "negative"
else put "not negative"
```

```output
big
five
not negative
```

## Related

[`switch`](switch.control.md)
