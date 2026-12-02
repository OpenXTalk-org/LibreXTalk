---
name: audioClip
type: object
layer: object model
status: built
synonyms: audioClips
rules: OBJ-14
compat: HyperCard, LiveCode
platforms: all
---

# audioClip

A sound kept in a stack. Not drawn.

## Syntax

```syntax
audioClip <number or name>
audioClip id <id> [of stack <stack>]
<ordinal> audioClip
audioClip <n> of <object>
```

## Examples

```xtalk
create audioClip "beep"
put the loudness of audioClip "beep"
```

```output
100
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md), [`play`](play.command.md)
