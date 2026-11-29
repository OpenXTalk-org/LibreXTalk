---
name: id
type: property
layer: object model
status: built
synonyms:
rules: OBJ-15
compat: HyperCard, LiveCode
platforms: all
---

# id

The object's id: unique within its stack (a stack's own id is unique in the engine), never reused, kept when saved. Applies to: every object. Read-only.

## Syntax

```syntax
the id of <object>
```

## Examples

```xtalk
create button "B"
put the id of button "B"
```

```output
3
```
