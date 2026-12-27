---
name: gsInstrumentNames
type: function
layer: standard library
status: built
synonyms: 
rules: PLY-15
compat: OpenXTalk (the General Music library)
platforms: all
---

# gsInstrumentNames

The 128 General MIDI instruments by name, one a line, in order.

## Syntax

```syntax
gsInstrumentNames([<drums> [, "csv"]])
```

## Description

The names suit a menu button's text, and the number of the line is the number [`play`](play.command.md) takes. With `true`, `"drums"`, or `"ch10"` they are the GS drum kits, with a number where there is no kit. With `"csv"` commas part them.

## Examples

```xtalk
put line 25 of gsInstrumentNames()
put line 33 of gsInstrumentNames("drums")
```

```output
Nylon Guitar
Jazz Kit
```

## Related

[`gsInstrumentNumber`](gsInstrumentNumber.function.md), [`gsPatchNumToName`](gsPatchNumToName.function.md)
