---
name: id
type: property
layer: object model
status: built
synonyms: short id, long id, abbreviated id
rules: OBJ-15, NAM-1
compat: HyperCard, LiveCode
platforms: all
---

# id

An object's id: unique within its stack (a stack's own id is unique in the engine), never reused, kept when saved. Read-only.

## Syntax

```syntax
the [short | long | abbreviated] id of <object>
```

## Description

| form | example |
|---|---|
| `the id`, `the short id` | `3` |
| `the abbreviated id` | `button id 3` |
| `the long id` | `button id 3 of card id 2 of stack "Untitled"` |

The long id is a full reference: keep it in a variable and use it anywhere an object is expected. (LiveCode's long id names the card and stack file instead; ours is the engine's own reference.)

## Examples

```xtalk
create button "B"
put the id of button "B"
put the long id of button "B" into tRef
set the label of tRef to "Go"
put the label of button "B"
```

```output
3
Go
```

## Related

[`name`](name.property.md)
