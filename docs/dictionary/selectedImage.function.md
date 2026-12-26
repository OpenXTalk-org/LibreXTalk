---
name: selectedImage
type: function
layer: engine, backend
status: built
synonyms:
rules: SEL-19
compat: LiveCode, OpenXTalk
platforms: all
---

# selectedImage

The image in which the select tool or the lasso chose something.

## Syntax

```syntax
the selectedImage
```

## Description

`image 2`, by its number; empty when nothing is chosen with those tools. An image chosen with the pointer tool is in [`the selectedObject`](selectedObject.function.md) instead.

## Examples

```xtalk norun
create image "Sketch"
set the rect of image "Sketch" to 10,10,60,60
choose pencil tool
drag from 20,20 to 30,30
choose select tool
drag from 15,15 to 40,40
put the selectedImage -- image 1
```

## Related

[`selectedObject`](selectedObject.function.md), [`choose`](choose.command.md)
