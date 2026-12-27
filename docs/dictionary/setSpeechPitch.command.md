---
name: setSpeechPitch
type: command
layer: standard library
status: built
synonyms: revSetSpeechPitch
rules: TTS-3
compat: LiveCode, OpenXTalk
platforms: all
---

# setSpeechPitch

Sets how high `speak` speaks.

## Syntax

```syntax
setSpeechPitch <pitch>
```

## Description

From 30 to 127, counted as notes are: 60 is middle C, and 12 more is an octave higher. Outside macOS, 60 is the voice's usual pitch, and it goes from half to twice as high. It counts from the next `speak`.

## Examples

```xtalk norun
setSpeechPitch 72
speak "Up here"
```

## Related

[`setSpeechSpeed`](setSpeechSpeed.command.md), [`speak`](speak.command.md)
