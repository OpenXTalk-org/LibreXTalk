---
name: comments
type: keyword
layer: core syntax
status: built
synonyms: --, #, /*
rules: LEX-7, LEX-9
compat: HyperCard, LiveCode
platforms: all
---

# comments

Text the engine skips: notes for people.

## Syntax

```syntax
-- a comment to the end of the line
# a comment to the end of the line
/* a comment that may sit inside a line, or span lines */
```

## Description

`--` and `#` run to the end of the line. `/* ... */` may sit inside a line or span several; an unclosed one makes the prompt ask for more lines. Comment marks inside a quoted string are part of the string.

## Examples

```xtalk
put 1 /* inside a line */ + 2 -- and to the end of the line
/* across
   lines */
put "a/*b"
```

```output
3
a/*b
```
