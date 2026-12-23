---
name: word
type: chunk
layer: engine
status: built
synonyms: words
rules: CHK-1, CHK-4, CHK-15, CHK-16, CHK-21
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# word

A word of text: a run of characters between spaces, tabs, or line breaks; a quoted string is one word.

## Syntax

```syntax
word <n> of <text>
word <n> to <m> of <text>
<ordinal> word of <text>
the number of words in <text>
```

## Description

A word that starts with a quotation mark runs to the next one, spaces and all, and keeps its quotes, as OpenXTalk does (CHK-21): `a "b c" d` has three words, and word 2 is `"b c"`. The closing quote ends the word even when letters follow it; with no closing quote the word runs to the end of the text. A quote inside a word (`a"b`) is an ordinary character. HyperCard 1.0's words are split by spaces only, so a stack that relies on a quoted phrase being several words counts them differently here. For words without punctuation, see [`trueWord`](trueWord.chunk.md).

`of`, `in`, and `from` mean the same. Reading a chunk that doesn't exist gives empty, as in HyperCard, LiveCode, and OpenXTalk; it is not an error, and `the result` is not changed (CHK-15). A host may show a warning for it (WRN-1): `xt run --warnings`, `:warnings` at the prompt, or the browser's console. A range that runs past the end reads what is there. Writing past the end pads items and lines with delimiters; for words and characters the text goes at the end (CHK-16). Deleting a chunk that doesn't exist does nothing.

## Examples

```xtalk
put word 2 of "one  two three"
put the number of words in "a b c"
put "[" & word 9 of "a b" & "]"
put "a b" into tText
put "!" into word 5 of tText
put tText
```

```output
two
3
[]
a b!
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md), [`trueWord`](trueWord.chunk.md), [`segment`](segment.chunk.md), [`sentence`](sentence.chunk.md), [`paragraph`](paragraph.chunk.md)
