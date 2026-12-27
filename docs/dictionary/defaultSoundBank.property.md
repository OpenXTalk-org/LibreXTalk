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
set the defaultSoundBank to <path or name>
```

## Description

Until it is set, it is the bank that plays here; set it to empty to go back to that. It is never empty. A bank is a file's path, or a name where the sounds are in no file: `libreXTalk Voices` is the built-in voices, which are always there. On macOS it starts as the system's own General MIDI bank (see [`soundBanks`](soundBanks.function.md)); where nothing can play a bank, as on Windows, Linux, and web pages for now, it is `libreXTalk Voices`.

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
