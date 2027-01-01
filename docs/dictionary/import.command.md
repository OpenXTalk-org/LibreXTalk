---
name: import
type: command
layer: core syntax, standard library
status: partial
synonyms: xtPictureFromFile
helpers: xtImportPaint, xtPictureInfo, xtPictureNotes, xtImportSnapshot, xtImportAudioClip, xtImportVideoClip, xtSoundKind, xtSoundAsWav
rules: IMG-6, IMG-22, SNP-2, MED-1, MED-2, MED-3, MED-4
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# import

Makes a new image from a picture file or from a snapshot of an object, or a new audioClip or videoClip from a sound or movie file.

## Syntax

```syntax
import paint from file <path>
import snapshot from [rect <rect> of] <object> [with effects] [at size <width,height>]
import audioClip from file <path>
import videoClip from file <path>
```

## Description

The picture is kept in the stack, in a new image on the current card: as large as the picture, in the middle of the card, and named after the file. Its long id is in `it`. PNG, GIF, JPEG, WebP, BMP, PBM, PGM, PPM, and PICT (QuickDraw, version 1 or 2, with or without its 512-byte header, or in a MacBinary, AppleSingle, or BinHex file) files are read; PICT and the portable formats are kept as PNG, as no browser draws them. What a PICT holds that isn't drawn, such as its text, is told as a warning. A file that can't be opened, or isn't a picture, is an error. Line art in pure black and white follows the look: its [`followColors`](followColors.property.md) is true (TWO-3).

`import snapshot` puts a picture of any object in a new image, in the middle of the current card; its long id is in `it`. The object is drawn as [`export snapshot`](export.command.md) draws it.

`import audioClip` keeps a sound in the stack, in a new [audioClip](audioClip.object.md) named after the file (MED-1). WAV, MP3, Ogg, FLAC, MP4 (M4A), and MIDI files are kept as they are; an MP4 or MOV file is a sound when it has no picture track (MED-4). AIFF and AU files become WAV files with the same samples, as browsers other than Safari play neither; a compressed AIFF-C is kept as it is, with a warning. `import videoClip` keeps a movie file as it is, in a new [videoClip](videoClip.object.md) (MED-2): MP4 (and MOV), WebM, AVI, and MPEG. Browsers play MP4 and WebM, not AVI or MPEG-1, so those are kept with a warning. `it` is the new clip's long id. A movie given to `import audioClip`, a sound to `import videoClip`, or a file that is neither, is an error.

An AIFF file's base note and loops come in with its sound, kept in the WAV file's sampler chunk, as a HyperCard stack's sounds keep theirs (MED-3). OpenXTalk's format has no place for them, so saving a stack in it says which were lost.

To show a file without keeping it in the stack, use [`reference`](reference.command.md), or set an image's or a player's [`filename`](filename.property.md). [`embed`](embed.command.md) reads a file into an image or a clip that is there already. Not built yet: mask files, and snapshots of the screen.

## Examples

```xtalk norun
import paint from file "flowers.jpeg"
put the width of it
import snapshot from button "OK" at size 200,80
import audioClip from file "chime.aiff"
import videoClip from file "intro.mp4"
```

## Related

[`export`](export.command.md), [`embed`](embed.command.md), [`reference`](reference.command.md), [`filename`](filename.property.md)
