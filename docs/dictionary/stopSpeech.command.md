---
name: stopSpeech
type: command
layer: standard library
status: built
synonyms: revStopSpeech
rules: TTS-1
compat: LiveCode, OpenXTalk
platforms: all
---

# stopSpeech

Stops what is being spoken.

## Syntax

```syntax
stopSpeech
```

## Description

Nothing happens when the computer isn't speaking.

## Examples

```xtalk norun
on mouseUp
  if isSpeaking() then stopSpeech else speak field "Story"
end mouseUp
```

## Related

[`speak`](speak.command.md), [`isSpeaking`](isSpeaking.function.md)
