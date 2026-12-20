---
name: backPattern
type: property
layer: object model, backend
status: built
synonyms: backgroundPattern, fillPat
rules: PAT-1, PAT-2, PAT-3, PAT-5, PIC-1, PIC-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# backPattern

An image drawn over and over where an object's backColor would show. Applies to: every object with colors.

## Syntax

```syntax
the backPattern of <object>
set the backPattern of <object> to { <imageID> | <patternNumber> }
set the backPattern of <object> to empty
the effective backPattern of <object>
```

## Description

The id of an image, looked for first in the object's stack and then in the others. The picture is drawn at its own size, however large its image is shown, starting at the object's top left corner. The image may be hidden. Where the picture is see-through, what is behind shows.

A pattern and its color take each other's place: setting one takes the other away. An empty one is inherited, as colors are, from the object's group, card, background, or stack; the nearest of the two set is drawn. A graphic is filled only with a pattern of its own, and a [`backGradient`](backGradient.property.md) is drawn instead of either.

The numbers 1 to 104 are MetaCard's patterns, unless the object's own stack has an image with that id: 1 is white, 12 black, 2 to 11 grays and dots, then hatches, waves, bricks (35), and checks (47), and from 65 patterns in color. OpenXTalk's others, up to 164, are kept but not drawn.

MetaCard's pictures are in a pack beside the engine, and a standalone carries only those its stack uses (PIC-1, PIC-2). One that a script works out, as in `to tNumber`, makes it carry all of that kind.

## Examples

```xtalk
create graphic "G"
set the backColor of graphic "G" to "red"
set the backPattern of graphic "G" to 1001
put the backPattern of graphic "G" && "[" & the backColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`backColor`](backColor.property.md), [`backGradient`](backGradient.property.md)
