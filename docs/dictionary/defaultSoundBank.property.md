---
name: defaultSoundBank
type: property
layer: engine, host
status: built
synonyms: 
rules: SBK-7
compat: libreXTalk
platforms: desktop
---

# defaultSoundBank

The path of the sound bank `play` uses for instruments when it names none.

## Syntax

```syntax
the defaultSoundBank
set the defaultSoundBank to <path>
```

## Description

Until it is set, it is the first bank the system has (see [`soundBanks`](soundBanks.function.md)); set it to empty to go back to that. `from soundBank` in [`play`](play.command.md) uses another bank for that music alone, and doesn't change this.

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
