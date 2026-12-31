---
name: xtPackPicture
type: function
layer: object model
status: built
synonyms: xtPackName
rules: PIC-3, HCI-1, HCI-2, HCI-3
compat:
platforms: all
---

# xtPackPicture

One of the pictures that come with libreXTalk, by its number, as the bytes of a PNG file, ready for an image's `text`. Empty if there is none.

## Syntax

```syntax
xtPackPicture("icon" | "pattern" | "cursor" | "brush" | "hypercard", <number>)
xtPackName("hypercard", <number>)
```

With `"hypercard"` it is an icon drawn for libreXTalk in place of the built-in HyperCard icon of that number, as the text of an SVG file, and `xtPackName` gives its name. A HyperCard stack that uses one gets it when it opens, in a substack named "Resources".

## Examples

```xtalk
create image "Copy"
set the text of image "Copy" to xtPackPicture("icon", 301)
```

## Related

[`xtPackNumbers`](xtPackNumbers.function.md), [`icon`](icon.property.md)
