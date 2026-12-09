---
name: +
type: operator
layer: core syntax, engine
status: built
synonyms:
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# +

Adds two numbers.

Empty counts as 0 here and in every arithmetic operator (OPR-7), as in OpenXTalk: `put item 3 of empty + 5` puts 5. A development host gets a warning each time. Text that isn't a number is still an error.

## Syntax

```syntax
<number> + <number>
```

## Examples

```xtalk
put 2 + 3 * 4
```

```output
14
```
