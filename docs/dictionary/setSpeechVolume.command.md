---
name: setSpeechVolume
type: command
layer: standard library
status: built
synonyms: revSetSpeechVolume
rules: TTS-3
compat: LiveCode, OpenXTalk
platforms: all
---

# setSpeechVolume

Sets how loud `speak` speaks.

## Syntax

```syntax
setSpeechVolume <volume>
```

## Description

From 0, silent, to 100, which it is at first. It counts from the next `speak`.

## Examples

```xtalk norun
setSpeechVolume 50
speak "Quietly now"
```

## Related

[`getSpeechVolume`](getSpeechVolume.function.md), [`speak`](speak.command.md)
