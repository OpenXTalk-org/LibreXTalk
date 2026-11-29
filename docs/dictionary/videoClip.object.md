---
name: videoClip
type: object
layer: object model
status: built
synonyms: videoClips
rules: OBJ-14
compat: HyperCard, LiveCode
platforms: all
---

# videoClip

A movie kept in a stack. Not drawn.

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
