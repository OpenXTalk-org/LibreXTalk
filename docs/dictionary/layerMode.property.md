---
name: layerMode
type: property
layer: object model
status: built
synonyms:
rules: PRT-20
compat: LiveCode, OpenXTalk
platforms: all
---

# layerMode

How OpenXTalk is to keep an object's picture while it draws.

## Syntax

```syntax
the [effective] layerMode of <object>
set the layerMode of <object> to {static | dynamic | scrolling | container}
```

## Description

`static` at first. OpenXTalk uses it to draw moving parts faster, when its compositor is on. Here it is kept, so that stacks that set it run unchanged and keep it when they are saved, but changes nothing: the browser decides for itself what to keep. So the `effective layerMode` is always `static`, which is OpenXTalk's answer without a compositor. Applies to: controls.

## Examples

```xtalk
create graphic "Ball"
set the layerMode of graphic "Ball" to "dynamic"
put the layerMode of graphic "Ball" && the effective layerMode of graphic "Ball"
```

```output
dynamic static
```

## Related

[`layer`](layer.property.md)
