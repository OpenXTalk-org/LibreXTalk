---
name: setSpeechVoice
type: command
layer: standard library
status: built
synonyms: revSetSpeechVoice
rules: TTS-2
compat: LiveCode, OpenXTalk
platforms: all
---

# setSpeechVoice

Chooses the voice for `speak`.

## Syntax

```syntax
setSpeechVoice <name>
```

## Description

One of [`speechVoices`](speechVoices.function.md); any other name goes back to the system's voice. It stops what is being spoken, and lasts until the program ends.

## Examples

```xtalk norun
setSpeechVoice "Samantha"
speak "How do I sound?"
```

## Related

[`speechVoices`](speechVoices.function.md), [`speak`](speak.command.md)
