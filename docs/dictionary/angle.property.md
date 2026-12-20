---
name: angle
type: property
layer: object model, backend
status: built
synonyms:
helpers: xtUnturned
rules: GRC-9, GRC-10, IMG-19, WID-1
compat: LiveCode (graphics, images, and the SVG Icon widget)
platforms: all
---

# angle

How many degrees a graphic's SVG path or regular polygon is turned, clockwise; on an oval, where its arc starts. Of an image: how many degrees its picture is shown turned, counterclockwise.

## Syntax

```syntax
the angle of <graphic>
set the angle of <graphic> to <degrees>
the angle of <image>
set the angle of <image> to <degrees>
```

## Description

0 at first, and from 0 to 359, as in LiveCode: 390 reads back as 30, and -30 as 330.

- **An SVG path** is turned about its own 0,0, after [`flipped`](flipped.property.md) has turned it upside down, and the turned shape is then fitted to the graphic's rect, as LiveCode's SVG Icon widget turns its icon. So a tall icon turned 90 degrees fills a wide rect.
- **A regular polygon** has its first corner at 3 o'clock, and the others clockwise from it; the angle turns them all clockwise.
- **An oval**'s angle is its [`startAngle`](startAngle.property.md): where its arc starts, counted counterclockwise from 3 o'clock. It shows only with an [`arcAngle`](arcAngle.property.md) of less than 360.

- **An image** is shown turned counterclockwise about its middle, and its rect grows to fit, unless its `lockLocation` is true. The picture itself isn't changed, so it can be turned again and again without blurring, and at 0 the image is as it was before. (OpenXTalk gives it its picture's own size then; libreXTalk keeps the size you gave it.) [`rotate`](rotate.command.md) turns the pixels themselves. Painting in a turned image, or setting its `imageData`, keeps what is shown and makes the angle 0.

An [`svgIcon`](svgIcon.object.md) keeps its angle as it was set, as the widget does: 370 stays 370. Applies to: graphics, images.

## Examples

```xtalk
create svgIcon "Arrow"
set the iconPath of widget "Arrow" to "M0 0 L10 5 L0 10 Z"
set the angle of widget "Arrow" to 90
put the angle of widget "Arrow"
```

```output
90
```

## Related

[`flipped`](flipped.property.md), [`startAngle`](startAngle.property.md), [`arcAngle`](arcAngle.property.md), [`SVGPath`](SVGPath.property.md)
