---
name: speak
type: command
layer: standard library
status: built
synonyms: revSpeak
rules: TTS-1, TTS-2, TTS-4
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# speak

Speaks text aloud.

## Syntax

```syntax
speak <text> [with voice <name>]
speak <text> with {male | female} voice
```

## Description

The script goes on while the computer speaks. A new `speak` stops the one before; to wait instead, use [`isSpeaking`](isSpeaking.function.md).

It uses the voices the system or the browser has, and brings none of its own. `with` chooses the voice for this text only, as in HyperCard; [`setSpeechVoice`](setSpeechVoice.command.md) chooses it for all. A voice that isn't there gives the system's own. Where nothing can speak, `the result` says so.

- **macOS:** the system's voices, through Apple's newest speech API that works there, else the `say` command.
- **Windows:** the system's voices.
- **Linux:** `spd-say`, from Speech Dispatcher, with whichever voice is set up there. That is often eSpeak, which sounds like a robot; set Speech Dispatcher up with Piper or RHVoice for better ones. Without it, `espeak-ng`.
- **A web page:** the browser's voices. A browser may stay silent until the person has clicked in the page.

## Examples

```xtalk norun
speak "Hello, world"
speak field "Story" with female voice
speak "The talking Mac" with voice "Fred"

wait until not isSpeaking()
speak "All done"
```

## Related

[`stopSpeech`](stopSpeech.command.md), [`isSpeaking`](isSpeaking.function.md), [`speechVoices`](speechVoices.function.md), [`setSpeechVoice`](setSpeechVoice.command.md)
