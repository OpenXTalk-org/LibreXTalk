---
name: sentence
type: chunk
layer: engine
status: built
synonyms: sentences
rules: CHK-24
compat: LiveCode
platforms: all
---

# sentence

A sentence of text, with the spaces after it.

## Syntax

```syntax
sentence <n> of <text>
sentence <n> to <m> of <text>
the number of sentences in <text>
```

## Description

Sentences are found by the Unicode sentence rules (Unicode Standard Annex #29), as OpenXTalk does. A sentence ends after `.`, `?`, or `!` (and any closing quotes or brackets) when spaces follow, and at every return; it keeps those spaces and the return, so the sentences together are the whole text. A period doesn't end a sentence before a digit (`3.14`), in an initial (`U.S.A`), or when the next word starts with a lowercase letter (`etc. and so on`), but it does after `Mr.`. Text without such punctuation is one sentence a line. Putting into a sentence replaces its spaces too: `put "X" into sentence 2 of "One. Two. Three."` gives `One. XThree.`

## Examples

```xtalk
put the number of sentences in "Hello there. How are you? Fine!"
put sentence 2 of "Hello there. How are you? Fine!"
```

```output
3
How are you? 
```

## Related

[`word`](word.chunk.md), [`trueWord`](trueWord.chunk.md), [`segment`](segment.chunk.md), [`sentence`](sentence.chunk.md), [`paragraph`](paragraph.chunk.md), [`sentenceOffset`](sentenceOffset.function.md)
