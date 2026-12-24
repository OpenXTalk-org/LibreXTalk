---
name: backslash
type: constant
layer: core syntax
status: built
synonyms:
rules: MHC-25
compat: HyperCard, LiveCode
platforms: all
---

# backslash

A backslash.

## Syntax

```syntax
backslash
```

## Description

Constants can't be assigned, and win over variables of the same name. HyperCard had no such constant, so a HyperCard script may use the name as a variable, and runs unchanged: where a script declares or sets a variable of that name it is the variable, and where none has a value it is the constant (MHC-25). OpenXTalk refuses to set it, so its scripts never do.

## Examples

```xtalk
put "a" & backslash & "b"
```

```output
a\b
```
