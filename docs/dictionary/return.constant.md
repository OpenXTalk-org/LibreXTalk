---
name: return
type: constant
layer: core syntax
status: built
synonyms: cr, linefeed, lf
rules: MHC-25
compat: HyperCard, LiveCode
platforms: all
---

# return

A line break: one line feed character (not a carriage return), as in OpenXTalk.

## Syntax

```syntax
return
cr
linefeed
lf
```

## Description

`return` and `linefeed` are HyperCard's own constants: they can't be assigned, and win over variables of the same name; `cr` and `lf`, which HyperCard didn't have, give way to a variable of that name, so a HyperCard script that uses `CR` as a variable runs unchanged (MHC-25).

## Examples

```xtalk
put charToNum(return)
put the number of lines of ("a" & cr & "b")
```

```output
10
2
```
