---
name: soundBanks
type: function
layer: standard library, host
status: built
synonyms: scanStdSoundBankDirectories
rules: SBK-7, SBK-13
compat: libreXTalk
platforms: desktop
---

# soundBanks

The sound banks the system has, one a line.

## Syntax

```syntax
soundBanks()
```

## Description

A sound bank holds the instruments a MIDI synthesizer plays: an `.sf2`, `.sf3`, or `.dls` file. The system's own comes first: on macOS the General MIDI bank in CoreAudio, on Windows `gm.dls`, on Linux FluidR3 or the default SoundFont if one is installed. Then come the files in the system's folders for them, on macOS `/Library/Audio/Sounds/Banks` and the same folder in your home folder.

Last is `libreXTalk Voices`, the built-in voices, which are a name and no file; in a web page it is the only one for now. [`the defaultSoundBank`](defaultSoundBank.property.md) is the one that plays when a script names none. A path has a `/` in it (or a `\` on Windows), and a name doesn't.

## Examples

```xtalk norun
repeat for each line tBank in soundBanks()
  put tBank
end repeat
```

## Related

[`play`](play.command.md), [`defaultSoundBank`](defaultSoundBank.property.md)
