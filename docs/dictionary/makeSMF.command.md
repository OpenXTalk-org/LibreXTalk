---
name: makeSMF
type: command
layer: standard library
status: built
synonyms:
rules: PLY-14
compat: libreXTalk
platforms: all
---

# makeSMF

Writes notes written as text into a MIDI file.

## Syntax

```syntax
makeSMF <notes>, <tempo>, <instrument>, <path>
```

## Description

The notes, tempo, and instrument are as [`playSentenceToMIDIData`](playSentenceToMIDIData.function.md) takes them; leave the tempo or the instrument empty for 120 and a piano. The path gets `.mid` if it doesn't end in it, and a file already there is replaced. If the file can't be written, the script stops with an error. SMF stands for Standard MIDI File. From UDI's makeSMF (2002), through the General Music library.

## Examples

```xtalk
on saveTune
  makeSMF "c4q e g c5h", 120, 1, "/Users/me/tune.mid"
end saveTune
```

## Related

[`playSentenceToMIDIData`](playSentenceToMIDIData.function.md), [`play`](play.command.md)
