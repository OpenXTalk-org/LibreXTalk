---
name: xtPackPicture
type: function
layer: object model
status: built
synonyms:
rules: PIC-3
compat:
platforms: all
---

# xtPackPicture

One of the pictures that come with libreXTalk, by its number, as the bytes of a PNG file, ready for an image's `text`. Empty if there is none.

## Syntax

```syntax
xtPackPicture("icon" | "pattern" | "cursor" | "brush", <number>)
```

## Examples

```xtalk
create image "Copy"
set the text of image "Copy" to xtPackPicture("icon", 301)
```

## Related

[`xtPackNumbers`](xtPackNumbers.function.md), [`icon`](icon.property.md)
