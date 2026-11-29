---
name: replace
type: command
layer: core syntax, engine
status: built
synonyms:
rules: TXT-1
compat: LiveCode
platforms: all
---

# replace

Replaces every occurrence of one text with another, in a container.

## Syntax

```syntax
replace <old> with <new> in <container>
```

## Description

Matching ignores case. The container is a variable, field, chunk, or array element. `replace` is a command only when `with` follows the first expression, so a handler named `replace` still works.

## Examples

```xtalk
put "The cat sat on the CAT mat" into t
replace "cat" with "dog" in t
put t
```

```output
The dog sat on the dog mat
```

## Related

[`put`](put.command.md), [`offset`](offset.function.md)
