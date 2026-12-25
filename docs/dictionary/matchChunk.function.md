---
name: matchChunk
type: function
layer: engine
status: built
synonyms:
rules: REX-1, REX-2
compat: LiveCode, OpenXTalk
platforms: all
---

# matchChunk

Whether a text has a match for a regular expression, and where its groups matched.

## Syntax

```syntax
matchChunk(<text>, <pattern> [, <startVariable>, <endVariable> ...])
```

## Description

Each group (a pair of parentheses) gives two variables: the numbers of its first and last characters. A group that took no part gives two empties. With no match the variables keep their values.

Matching always tells capitals from small letters; start the pattern with `(?i)` to ignore the difference. The patterns are those of [`matchText`](matchText.function.md).

## Examples

```xtalk
put "Call 555-1234 now" into tText
if matchChunk(tText, "(\d+-\d+)", tStart, tEnd) then
  put tStart && tEnd
  put char tStart to tEnd of tText
end if
```

```output
6 13
555-1234
```

## Related

[`matchText`](matchText.function.md), [`replaceText`](replaceText.function.md), [`offset`](offset.function.md)
