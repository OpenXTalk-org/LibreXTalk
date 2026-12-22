---
name: prepare videoClip
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtPrepareVideoClip
rules: PLY-6
compat: LiveCode, OpenXTalk
platforms: all
---

# prepare videoClip

Readies a movie before `play` needs it.

## Syntax

```syntax
prepare videoClip <clip or file path> [looping] [at <h>,<v>]
```

## Description

OpenXTalk loads the movie early, so that a `play videoClip` with the same words starts at once. In libreXTalk a player streams its media as it plays, so there is nothing to load: `prepare videoClip` finds the clip, or the file, and sets `the result` to `invalid URL: ...` when neither is there (PLY-6). `looping` and `at` are taken, as `play` takes them, and change nothing.

## Examples

```xtalk
create videoClip "Intro"
prepare videoClip "Intro" looping
put "[" & the result & "]"
```

```output
[]
```

## Related

[`play`](play.command.md), [`player`](player.object.md), [`prepare image`](prepare-image.command.md)
