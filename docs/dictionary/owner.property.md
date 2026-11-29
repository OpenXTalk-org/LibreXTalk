---
name: owner
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# owner

The object that holds this one; empty for a stack. Applies to: every object. Read-only.

## Syntax

```syntax
the owner of <object>
```

## Examples

```xtalk
create button "B"
put the owner of button "B"
```

```output
card id 2 of stack id 1
```
