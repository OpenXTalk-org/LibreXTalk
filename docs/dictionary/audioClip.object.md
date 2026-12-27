---
name: audioClip
type: object
layer: object model
status: built
synonyms: audioClips
rules: OBJ-14, MHC-18, MED-1, MED-5, MED-6
compat: HyperCard, LiveCode
platforms: all
---

# audioClip

A sound kept in a stack. Not drawn.

Its `text` is its sound as a file's bytes. The clips of OpenXTalk, LiveCode, and MetaCard stacks are kept when they are imported: an audioClip's samples become a WAV file, and a videoClip keeps its movie file as it is (OXT-17).

A stack imported from HyperCard brings its sounds (`snd ` resources) as audioClips named as the resources are, so `play "Boing"` finds them (MHC-18): 8-bit and 16-bit samples and mu-law become WAV files; sounds compressed as MACE or IMA aren't decoded, and `the result` names each one left out.

`import audioClip from file <path>` makes one from a sound file (MED-1): see [`import`](import.command.md).

A clip can be linked instead: its [`filename`](filename.property.md) is the path or web address of a sound file, which `play` reads each time (MED-5). It is one or the other: setting the `filename` removes the sound kept in the stack, and setting the `text` removes the link.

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
