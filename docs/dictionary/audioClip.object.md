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

Its `text` is its sound as a file's bytes. The clips of OpenXTalk, LiveCode, and MetaCard stacks are kept when they are imported: an audioClip's samples become a WAV file, and a videoClip keeps its movie file as it is (OXT-17).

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
