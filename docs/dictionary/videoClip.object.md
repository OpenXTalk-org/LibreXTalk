---
name: videoClip
type: object
layer: object model
status: built
synonyms: videoClips
rules: OBJ-14, MED-2, MED-5, MED-6
compat: HyperCard, LiveCode
platforms: all
---

# videoClip

A movie kept in a stack. Not drawn.

`import videoClip from file <path>` makes one from a movie file, kept as it is (MED-2): see [`import`](import.command.md).

A clip can be linked instead: its [`filename`](filename.property.md) is the path or web address of a movie file, which `play` reads each time (MED-5). Setting it removes the movie kept in the stack.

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
