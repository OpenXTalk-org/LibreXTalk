---
name: gsPatchNumToName
type: function
layer: standard library
status: built
synonyms: 
rules: PLY-15
compat: OpenXTalk (the General Music library)
platforms: all
---

# gsPatchNumToName

The name of a General MIDI patch by its number from 0, as MIDI data has it.

## Syntax

```syntax
gsPatchNumToName(<number> [, <drums>])
```

## Description

This one counts from 0, as in the General Music library; [`play`](play.command.md) and [`gsInstrumentNumber`](gsInstrumentNumber.function.md) count from 1. With `true`, `"drums"`, or `"ch10"` it names a drum kit.

## Examples

```xtalk
put gsPatchNumToName(24)
put gsPatchNumToName(0, "drums")
```

```output
Nylon Guitar
Standard Kit
```

## Related

[`gsInstrumentNames`](gsInstrumentNames.function.md)
