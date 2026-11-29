---
name: return
type: constant
layer: core syntax
status: built
synonyms: cr, linefeed, lf
rules:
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

Constants can't be assigned, and win over variables of the same name.

## Examples

```xtalk
put charToNum(return)
put the number of lines of ("a" & cr & "b")
```

```output
10
2
```
