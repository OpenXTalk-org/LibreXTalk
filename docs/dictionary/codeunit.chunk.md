---
name: codeunit
type: chunk
layer: engine
status: partial
synonyms: codeunits
rules: CHK-28
compat: LiveCode, OpenXTalk
platforms: all
---

# codeunit

A UTF-16 code unit of a text: a character, or half of one past U+FFFF.

## Syntax

```syntax
codeunit <n> of <text>
codeunit <n> to <m> of <text>
<ordinal> codeunit of <text>
the number of codeunits in <text>
```

## Description

Most characters are one codeunit, the same as a [`char`](char.chunk.md). A character past U+FFFF, such as an emoji, is two, so counts and places match those of programs that count in UTF-16.

`partial`: text here can't hold half of such a character. A half that is read alone, or left behind when the other half is changed or deleted, becomes the replacement character, U+FFFD; OpenXTalk keeps the half, and joining the two gives the character back. The numbers are the same as OpenXTalk's, and a range with both halves gives the whole character. In a field, selecting or styling a half takes the whole character.

## Examples

```xtalk
put "a" & numToCodepoint(128512) & "b" into tText
put the number of codeunits in tText && the number of chars in tText
put codeunit 4 of tText
put codeunit 2 to 3 of tText is char 2 of tText
```

```output
4 3
b
true
```

## Related

[`char`](char.chunk.md), [`byte`](byte.chunk.md), [`codeunitOffset`](codeunitOffset.function.md)
