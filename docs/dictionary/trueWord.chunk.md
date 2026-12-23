---
name: trueWord
type: chunk
layer: engine
status: built
synonyms: trueWords
rules: CHK-22
compat: LiveCode
platforms: all
---

# trueWord

A word by the Unicode word rules, without the punctuation around it.

## Syntax

```syntax
trueWord <n> of <text>
trueWord <n> to <m> of <text>
the number of trueWords in <text>
```

## Description

Words are found as Unicode Standard Annex #29 finds them, as OpenXTalk does: an apostrophe, period, or colon between letters stays in the word (`it's`, `U.S.A`, `ok:no`), so do a comma or period between digits (`1,000`, `3.14`) and `_`, while hyphens, slashes, quotes, and brackets split words and are in none. Only pieces with a letter, a digit, or an ideograph are trueWords. Deleting a trueWord removes it alone and leaves the spaces and punctuation around it. Chinese and Japanese text is split one ideograph at a time; OpenXTalk joins them by a dictionary.

## Examples

```xtalk
put the number of trueWords in "it's a dog-eat-dog world, ok?"
put trueWord 3 of "it's a dog-eat-dog world, ok?"
```

```output
7
dog
```

## Related

[`word`](word.chunk.md), [`trueWord`](trueWord.chunk.md), [`segment`](segment.chunk.md), [`sentence`](sentence.chunk.md), [`paragraph`](paragraph.chunk.md), [`trueWordOffset`](trueWordOffset.function.md)
