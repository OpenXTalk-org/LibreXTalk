---
name: gsInstrumentNumber
type: function
layer: standard library
status: built
synonyms: 
rules: PLY-15
compat: libreXTalk
platforms: all
---

# gsInstrumentNumber

The number, from 1, of the General MIDI instrument with a name or part of one.

## Syntax

```syntax
gsInstrumentNumber(<name>)
```

## Description

A whole name comes first; else it is the first with that text in its name. Capitals, spaces, and hyphens don't matter. A drum kit is 16384 and its number. Empty if there is none. [`play`](play.command.md) finds `with instrument` the same way.

## Examples

```xtalk
put gsInstrumentNumber("Nylon Guitar")
put gsInstrumentNumber("distorted")
```

```output
25
31
```

## Related

[`gsInstrumentNames`](gsInstrumentNames.function.md), [`gsPatchNumToName`](gsPatchNumToName.function.md)
