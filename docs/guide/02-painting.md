# Painting

The paint tools paint into an **image**'s pixels, as HyperCard's did. Choose a tool in the Tools palette's Paint section, or with [`choose`](../dictionary/choose.command.md), and drag in an image; with no image under the press, the stroke makes one.

## Choosing a tool and a brush

In the Tools palette, click a paint tool. The BRUSH # item shows the brush's shape; click it for a menu of MetaCard's 36 shapes, with a row of libreXTalk's tonal brushes under them. A script chooses with the same words:

```xtalk
choose brush tool
set the brush to 7
put the tool && the brush
```

```output
brush tool 7
```

The brush paints in [`the brushColor`](../dictionary/brush.property.md), and the pencil and lines in `the penColor`. A script paints with [`drag`](../dictionary/drag.command.md), as if the mouse did: `drag from 10,10 to 100,40`.

## Soft, spaced, and see-through brushes

Tools > Brush Settings... (or a double-click on BRUSH #) opens the **Brush Settings** palette. Its three sliders set how hard a round brush's edge is, how far apart its dabs are, and how opaque a whole stroke is. They are settings a script can set too:

```xtalk
set the brushHardness to 0
set the brushSpacing to 50
set the brushOpacity to 60
put the brushHardness && the brushSpacing && the brushOpacity
```

```output
0 50 60
```

A hardness of 0 fades from the middle of the brush to its edge; 100 is the hard edge brushes have always had. A stroke at less than full opacity is laid down once, so it never gets darker where it crosses itself.

## Tonal brushes

libreXTalk has twelve brushes of its own that cover only part of some pixels, so a stroke has texture: chalk (210001), charcoal (210002), bristle fan (210003), splatter (210004), stipple (210005), halftone dot (210006), soft round (210007), grass (210008), leaf (210009), star (210010), hatching (210011), and cloud (210012). Pick one from the BRUSH # menu, or by its number:

```xtalk
set the brush to 210003
put the brush
```

```output
210003
```

An image of your own works as a brush too: set the brush to its id. It paints by its transparency, or, if it has none, by its grays: black paints fully, white not at all. The Tour's Brushes card has all twelve to try.

## Painting with a pattern

With [`the brushPattern`](../dictionary/brush.property.md) set, the brush, the bucket, and the inside of filled shapes paint that picture, repeated, in place of the brushColor. A number from 1 to 104 is one of MetaCard's patterns; an image's id uses that image. `the penPattern` does the same for the pencil and lines.

```xtalk
set the brushPattern to 22
put the brushPattern
set the brushPattern to empty
```

```output
22
```

With Shift down, a line turns to the nearest of [`the slices`](../dictionary/brush.property.md) angles: 16 by default, every 22.5 degrees.

## Choosing part of a picture

The select tool chooses a box of an image's pixels. Drag the chosen part to move it, press Delete to clear it, or turn it with [`flip`](../dictionary/flip.command.md) and [`rotate`](../dictionary/rotate.command.md).

## Selecting with the lasso

Choose the lasso and draw a loop around the pixels you want. When you let go, the lasso tightens around the picture, as HyperCard's does: blank space between your loop and what is painted is let go, so only the painted pixels are chosen, and blank space closed in by paint stays. Hold Option (Alt) while you let go to keep the whole loop, blank space and all.

The moving dashes, the "marching ants", then follow the selection's own shape, outlining exactly the pixels chosen rather than a box around them. Drag inside it to move those pixels, press Delete to clear them, or turn them with `flip` and `rotate`. Copying and pasting a selection is still to come.
