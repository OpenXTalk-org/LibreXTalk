---
name: recordInput
type: property
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordInput

Where `record sound` listens.

## Syntax

```syntax
the recordInput
set the recordInput to <input>
```

## Description

`dflt` to start: the input chosen in the system's settings. `none` records nothing. On Linux it can be a device's name as the recorder knows it, such as `hw:1`. QuickTime's other names (`imic`, `cd`) give the system's input too.

## Examples

```xtalk
set the recordInput to "dflt"
put the recordInput
```

```output
dflt
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
