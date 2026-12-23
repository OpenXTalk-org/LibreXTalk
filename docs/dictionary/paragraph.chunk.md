---
name: paragraph
type: chunk
layer: engine
status: built
synonyms: paragraphs
rules: CHK-25
compat: LiveCode
platforms: all
---

# paragraph

A paragraph of text: the text between returns.

## Syntax

```syntax
paragraph <n> of <text>
paragraph <n> to <m> of <text>
the number of paragraphs in <text>
```

## Description

Paragraphs are split by returns whatever [`the lineDelimiter`](lineDelimiter.property.md) is, as OpenXTalk does. An empty paragraph counts, and a return at the very end ends the last paragraph rather than starting a new one, as for lines. Putting text into a paragraph past the end adds it at the end, with no returns added.

## Examples

```xtalk
put the number of paragraphs in ("a" & return & return & "b")
put paragraph 3 of ("a" & return & return & "b")
```

```output
3
b
```

## Related

[`word`](word.chunk.md), [`trueWord`](trueWord.chunk.md), [`segment`](segment.chunk.md), [`sentence`](sentence.chunk.md), [`paragraph`](paragraph.chunk.md), [`line`](line.chunk.md), [`paragraphOffset`](paragraphOffset.function.md)
