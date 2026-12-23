---
name: segment
type: chunk
layer: engine
status: built
synonyms: segments
rules: CHK-23
compat: LiveCode
platforms: all
---

# segment

A run of text between spaces, tabs, and returns.

## Syntax

```syntax
segment <n> of <text>
segment <n> to <m> of <text>
the number of segments in <text>
```

## Description

Segments are split as [`word`](word.chunk.md)s are, as observed in OpenXTalk: a quoted string is one segment, quotes and all.

## Examples

```xtalk
put segment 2 of "p q,r  s"
put the number of segments in "a b  c"
```

```output
q,r
3
```

## Related

[`word`](word.chunk.md), [`trueWord`](trueWord.chunk.md), [`segment`](segment.chunk.md), [`sentence`](sentence.chunk.md), [`paragraph`](paragraph.chunk.md), [`segmentOffset`](segmentOffset.function.md)
