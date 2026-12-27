---
name: unloadSpeech
type: command
layer: standard library
status: built
synonyms: revUnloadSpeech
rules: TTS-1
compat: LiveCode, OpenXTalk
platforms: all
---

# unloadSpeech

Stops speaking, for scripts from OpenXTalk.

## Syntax

```syntax
unloadSpeech
```

## Description

There it also frees the memory speech uses; here nothing stays in memory, so scripts don't need it.

## Examples

```xtalk norun
on closeStack
  unloadSpeech
end closeStack
```

## Related

[`stopSpeech`](stopSpeech.command.md)
