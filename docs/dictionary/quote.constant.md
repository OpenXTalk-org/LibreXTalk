---
name: quote
type: constant
layer: core syntax
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# quote

The double quote character, which strings can't otherwise contain.

## Syntax

```syntax
quote
```

## Description

Constants can't be assigned, and win over variables of the same name.

## Examples

```xtalk
put quote & "hi" & quote
```

```output
"hi"
```
