---
name: setSpeechSpeed
type: command
layer: standard library
status: built
synonyms: revSetSpeechSpeed
rules: TTS-3
compat: LiveCode, OpenXTalk
platforms: all
---

# setSpeechSpeed

Sets how fast `speak` speaks.

## Syntax

```syntax
setSpeechSpeed <wordsPerMinute>
```

## Description

From 1 to 300 words a minute; people speak English at about 150. It counts from the next `speak`; in OpenXTalk it changes the one being spoken too.

## Examples

```xtalk norun
setSpeechSpeed 120
speak "Nice and slow"
```

## Related

[`setSpeechPitch`](setSpeechPitch.command.md), [`speak`](speak.command.md)
