---
name: isSpeaking
type: function
layer: standard library
status: built
synonyms: revIsSpeaking
rules: TTS-1
compat: LiveCode, OpenXTalk
platforms: all
---

# isSpeaking

Whether the computer is speaking.

## Syntax

```syntax
isSpeaking()
```

## Description

`true` or `false`.

## Examples

```xtalk norun
speak "One moment"
wait until not isSpeaking()
beep
```

## Related

[`speak`](speak.command.md), [`stopSpeech`](stopSpeech.command.md)
