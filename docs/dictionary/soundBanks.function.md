---
name: soundBanks
type: function
layer: standard library, host
status: built
synonyms: scanStdSoundBankDirectories
rules: SBK-7
compat: libreXTalk
platforms: desktop
---

# soundBanks

The sound banks the system has, one path a line.

## Syntax

```syntax
soundBanks()
```

## Description

A sound bank holds the instruments a MIDI synthesizer plays: an `.sf2`, `.sf3`, or `.dls` file. The system's own comes first: on macOS the General MIDI bank in CoreAudio, on Windows `gm.dls`, on Linux FluidR3 or the default SoundFont if one is installed. Then come the files in the system's folders for them, on macOS `/Library/Audio/Sounds/Banks` and the same folder in your home folder.

The first is [`the defaultSoundBank`](defaultSoundBank.property.md) until a script sets another. In a web page there are none.

## Examples

```xtalk norun
repeat for each line tBank in soundBanks()
  put tBank
end repeat
```

## Related

[`play`](play.command.md), [`defaultSoundBank`](defaultSoundBank.property.md)
