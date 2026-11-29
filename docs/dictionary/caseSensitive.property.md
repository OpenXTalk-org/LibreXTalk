---
name: caseSensitive
type: property
layer: engine
status: built
synonyms:
rules: TXT-4
compat: LiveCode
platforms: all
---

# caseSensitive

Whether comparisons, `replace`, text sorts, and the offset functions respect case. False by default.

## Syntax

```syntax
the caseSensitive
set the caseSensitive to true | false
```

## Description

Like `the numberFormat`, it starts as false in every handler and lasts until the handler ends; code run by `do` shares its handler's. As in LiveCode, as remembered.

## Examples

```xtalk
put "Abc" = "abc"
set the caseSensitive to true
put "Abc" = "abc"
```

```output
true
false
```

## Related

[`replace`](replace.command.md), [`wordOffset`](wordOffset.function.md), [`=`](equals.operator.md)
