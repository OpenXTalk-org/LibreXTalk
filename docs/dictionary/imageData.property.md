---
name: imageData
type: property
layer: object model
status: built
synonyms: alphaData, maskData
rules: IMG-1, IMG-2, IMG-3
compat: LiveCode, OpenXTalk
platforms: all
---

# imageData

An image's pixels, as it shows them.

## Syntax

```syntax
the imageData of <image>
set the imageData of <image> to <binaryData>
the alphaData of <image>
the maskData of <image>
```

## Description

The pixels are counted from the top left, a row at a time, at the size of the image's rect: a picture shown at another size is read as it is shown (IMG-3). `the imageData` has 4 bytes a pixel: a zero byte, then red, green, and blue. `the alphaData` has 1 byte a pixel, from 0 (clear) to 255 (solid); `the maskData` 1 byte a pixel, 255 where the pixel isn't clear and 0 where it is. A new image is clear. This is the form OpenXTalk gives them (observed 2026-12-11).

Setting one changes those pixels and keeps the rest: setting the imageData keeps the alpha. An image with no picture yet is clear, and setting its imageData makes it all solid, as in OpenXTalk. Data too short leaves the pixels past its end as they were.

The image keeps its picture as a file, the smallest form: a picture changed by painting or by setting its pixels becomes a PNG (IMG-2), saved with a palette of 1, 2, 4, or 8 bits a pixel when it has 256 colors or fewer, so a black-and-white picture stays 1 bit. Only PNG pictures can be read so far (IMG-1); GIF, JPEG, and WebP are planned. A program built without the picture codec (`xt-image`) can't read or set pixels.

## Examples

```xtalk
create image "Dot"
set the rect of image "Dot" to 0,0,2,1
put the length of the imageData of image "Dot" && the length of the alphaData of image "Dot"
set the imageData of image "Dot" to numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255)
put byteToNum(byte 2 of the imageData of image "Dot") && byteToNum(byte 1 of the alphaData of image "Dot")
```

```output
8 2
255 255
```

## Related

[`brushMirrors`](brushMirrors.property.md), [`svgXML`](svgXML.property.md)
