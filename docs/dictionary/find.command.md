---
name: find
type: command
layer: core syntax, engine
status: built
synonyms:
rules: FND-1, FND-2
compat: HyperCard, LiveCode
platforms: all
---

# find

Searches the fields of the stack's cards for text, goes to the card it is on, and selects it.

## Syntax

```syntax
find [normal | string | chars | whole | word | words] <text> [in <field>]
```

## Description

| form | matches |
|---|---|
| `find` (or `find normal`) | the text at the start of a word |
| `find string`, `find chars` | the text anywhere |
| `find whole`, `find word`, `find words` | the text as whole words |

The search ignores case, starts on the current card, and wraps around once; a repeated `find` goes on after the last match. Going to the card sends `closeCard` and `openCard`. When found, `the result` is empty and `the foundText` and its relatives say what and where; otherwise `the result` is `not found`. As HyperCard and LiveCode do, as remembered; to check against OXT's documentation.

## Examples

```xtalk
create field "Notes"
put "apples and pears" into field "Notes"
find "pear"
put the foundText && the foundChunk
find whole "pear"
put the result
```

```output
pear char 12 to 15 of field 1
not found
```

## Related

[`foundText`](foundText.function.md), [`select`](select.command.md)
