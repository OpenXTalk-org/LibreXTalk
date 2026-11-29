---
name: field
type: object
layer: object model
status: built
synonyms: fld, fields, flds
rules:
compat: HyperCard, LiveCode
platforms: all
---

# field

A field: text a person can read and type. A field is a container.

## Syntax

```syntax
field <number or name>
field id <id> [of stack <stack>]
<ordinal> field
field <n> of <object>
```

## Examples

```xtalk
create field "Notes"
put "hello there" into field "Notes"
put word 2 of field "Notes"
```

```output
there
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
