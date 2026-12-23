---
name: image
type: object
layer: object model
status: built
synonyms: images
rules: DRW-5, DRW-6, DRW-7, IMG-22
compat: HyperCard, LiveCode
platforms: all
---

# image

An image, shown from a file.

Its `text` is its picture's bytes: PNG, JPEG, GIF, WebP, or SVG (which becomes its [`svgXML`](svgXML.property.md)), or BMP, PBM, PGM, PPM, or PICT, which are shown as PNG made from them: `put url ("binfile:" & tPath) into image 1` keeps a file's bytes as they are. It can also be a drawing compiled by LiveCode's `drawingSvgCompile`, as images in stacks made with LiveCode or OpenXTalk hold them: the image keeps those bytes, so `the text` gives them back, and shows the drawing as SVG. Its "current colour" is the image's backColor. A drawing that is damaged part of the way through shows what comes before the damage.

## Syntax

```syntax
image <number or name>
image id <id> [of stack <stack>]
<ordinal> image
image <n> of <object>
```

## Examples

```xtalk
create image "Logo"
put the number of images
```

```output
1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
