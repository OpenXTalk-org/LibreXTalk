---
name: if
type: control
layer: core syntax
status: built
synonyms: else
rules: CTL-7, CTL-13, CTL-19, CTL-20, CTL-21, CTL-22, TOL-13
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

An empty condition, such as a global no script has set yet, counts as false (TOL-13). Any other text that isn't `true` or `false` is an error.

The one-line form may have its `else` on the next line, as in HyperTalk.

`then` may start the next line, even after comment lines. As in HyperCard, the statement after `then` or `else` may also be a whole block: an `if` block, which then owns the `end if` (`if a then if b then`, its lines, `end if`), or a `repeat` block (`else repeat ... end repeat`).

In an `else` block, a second `else` alone on its line is skipped and the block goes on, as in OpenXTalk (CTL-22).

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
if n > 1 then if n < 9 then
  put "one digit"
end if
if n is 0 then put "zero"
else repeat 2 times
  put "again"
end repeat
```

```output
big
five
not negative
one digit
again
again
```

## Related

[`switch`](switch.control.md)
