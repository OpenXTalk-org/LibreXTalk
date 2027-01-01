---
name: id
type: property
layer: object model
status: built
synonyms: short id, long id, abbreviated id
rules: OBJ-15, NAM-1, OBJ-43, IMG-24, IMG-25
compat: HyperCard, LiveCode
platforms: all
---

# id

An object's id: unique within its stack (a stack's own id is unique in the engine), never reused, kept when saved. Read-only, but for an image's, which can be set to a number no other object of its stack has (IMG-24), so that icons keep their numbers. In a stack from HyperCard (its `HCAddressing` is true) an image's id can also be below 0, as icon resources of the classic Mac could be (IMG-25): `image id -16491`. Elsewhere setting one to 0 or below is ignored, as in OpenXTalk.

## Syntax

```syntax
the [short | long | abbreviated] id of <object>
set the id of <image> to <number>
```

## Description

| form | example |
|---|---|
| `the id`, `the short id` | `3` |
| `the abbreviated id` | `button id 3` |
| `the long id` | `button id 3 of card id 2 of stack "Untitled"` |

The long id is a full reference: keep it in a variable and use it anywhere an object is expected. (LiveCode's long id names the card and stack file instead; ours is the engine's own reference.)

**HyperCard ids.** In HyperCard a button's or field's id is unique only on its card or background. An imported HyperCard stack keeps each part's id as its `hcID`, and has [`HCAddressing`](HCAddressing.property.md) on; then `the id`, the short and abbreviated ids, and `button id 7` use the kept id, looked for on the card (or, for `bkgnd` and for fields, its background), as in HyperCard (OBJ-43). The long id stays the stack-wide reference.

```xtalk
create button "B"
set the HCAddressing of this stack to true
set the hcID of button "B" to 7
put the id of button "B"
put the short name of card button id 7
```

```output
7
B
```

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
