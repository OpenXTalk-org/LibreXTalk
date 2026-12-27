---
name: getSpeechVolume
type: function
layer: standard library
status: built
synonyms: revGetSpeechVolume
rules: TTS-3
compat: LiveCode, OpenXTalk
platforms: all
---

# getSpeechVolume

How loud `speak` speaks, from 0 to 100.

## Syntax

```syntax
getSpeechVolume()
```

## Description

100 until [`setSpeechVolume`](setSpeechVolume.command.md) changes it.

## Examples

```xtalk norun
put getSpeechVolume() into tBefore
setSpeechVolume 30
speak "Shh"
```

## Related

[`setSpeechVolume`](setSpeechVolume.command.md)
