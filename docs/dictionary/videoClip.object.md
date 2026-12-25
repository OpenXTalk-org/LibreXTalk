---
name: videoClip
type: object
layer: object model
status: built
synonyms: videoClips
rules: OBJ-14, MED-2
compat: HyperCard, LiveCode
platforms: all
---

# videoClip

A movie kept in a stack. Not drawn.

`import videoClip from file <path>` makes one from a movie file, kept as it is (MED-2): see [`import`](import.command.md).

## Syntax

```syntax
videoClip <number or name>
videoClip id <id> [of stack <stack>]
<ordinal> videoClip
videoClip <n> of <object>
```

## Examples

```xtalk
create videoClip "intro"
put the scale of videoClip "intro"
```

```output
1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
