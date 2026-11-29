---
name: graphic
type: object
layer: object model
status: built
synonyms: graphics
rules:
compat: HyperCard, LiveCode
platforms: all
---

# graphic

A graphic: a rectangle, rounded rectangle, or oval, by its style.

## Syntax

```syntax
graphic <number or name>
graphic id <id> [of stack <stack>]
<ordinal> graphic
graphic <n> of <object>
```

## Examples

```xtalk
create graphic "Box"
put the style of graphic "Box"
```

```output
rectangle
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
