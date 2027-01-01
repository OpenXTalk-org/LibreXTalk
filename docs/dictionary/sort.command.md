---
name: sort
type: command
layer: core syntax, engine
status: built
synonyms:
rules: TXT-2
compat: HyperCard, LiveCode
platforms: all
---

# sort

Sorts the lines or items of a container.

## Syntax

```syntax
sort [lines | items of] <container> [ascending | descending] [text | numeric | international | datetime] [by <key>]
```

## Description

Lines are the default. A text sort is alphabetical, ignoring case (`international` is the same for now). A numeric sort orders by value, and text that is not a number stays after the numbers, in either direction. With `by`, the key is worked out for each piece, which is in the variable `each`. Equal keys keep their order. A return after the last line stays at the end, so lines can go on being added after a sort; an empty item at the end is sorted like any other (TXT-10). A `datetime` sort orders by date and time, and text that is not a date stays after the dates.

## Examples

```xtalk
put "10,9,100,2" into n
sort items of n numeric
put n
put "Ada 36" & return & "Bob 25" & return & "Di 19" into t
sort lines of t descending numeric by word 2 of each
put line 1 of t
```

```output
2,9,10,100
Ada 36
```

## Related

[`split`](split.command.md)
