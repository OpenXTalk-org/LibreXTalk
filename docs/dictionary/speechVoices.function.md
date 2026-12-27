---
name: speechVoices
type: function
layer: standard library
status: built
synonyms: revSpeechVoices
rules: TTS-2
compat: LiveCode, OpenXTalk
platforms: all
---

# speechVoices

The names of the voices, one a line.

## Syntax

```syntax
speechVoices([{"male" | "female" | "neuter"}])
```

## Description

With a gender, only the voices known to have it: macOS, browsers, and Speech Dispatcher don't tell, so there it goes by well-known names and leaves out the others.

## Examples

```xtalk norun
put speechVoices() into field "Voices"
speak "Surprise" with voice (any line of speechVoices())
```

## Related

[`setSpeechVoice`](setSpeechVoice.command.md), [`speak`](speak.command.md)
