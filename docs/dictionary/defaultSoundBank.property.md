---
name: defaultSoundBank
type: property
layer: engine, host
status: built
synonyms: 
rules: SBK-7, SBK-13
compat: libreXTalk
platforms: desktop
---

# defaultSoundBank

The sound bank `play` uses for instruments when it names none.

## Syntax

```syntax
the defaultSoundBank
set the defaultSoundBank to <path or "internal">
```

## Description

Until it is set, it is the bank that plays here; set it to empty to go back to that. It is never empty: it is a file's path, or `internal`, the sounds the player has itself, in no file. On macOS it starts as the system's own General MIDI bank (see [`soundBanks`](soundBanks.function.md)). Where nothing can play a bank file, as in web pages for now, and on Windows and Linux without the `fluidsynth` program, it is `internal`.

`from soundBank` in [`play`](play.command.md) uses another bank for that music alone, and doesn't change this.

## Examples

```xtalk
set the defaultSoundBank to "/Music/Grand.sf2"
put the defaultSoundBank
```

```output
/Music/Grand.sf2
```

## Related

[`play`](play.command.md), [`soundBanks`](soundBanks.function.md)
