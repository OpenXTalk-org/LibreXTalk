---
name: templateButton
type: object
layer: object model
status: built
synonyms: templateStack, templateBackground, templateCard, templateGroup, templateField, templateScrollbar, templateGraphic, templateImage, templateAudioClip, templateVideoClip, reset the templates
rules: TPL-1, TPL-2, TPL-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# templateButton

The object every new button is made from. Each built-in kind has one: `the templateStack`, `the templateCard`, `the templateField`, `the templateGraphic`, `the templateImage`, and the rest.

## Syntax

```syntax
set the <property> of the templateButton to <value>
the <property> of the templateButton
reset the templateButton
```

## Description

Set a template's properties, and every object of its kind that `create` makes after that has them too: each property that differs from the kind's default, and the script, but not the name, which `create` gives. A tools palette uses this to choose what the next button or graphic will look like.

`reset the templateButton` puts a template back to the kind's defaults.

A template belongs to no stack and isn't saved. Its name, in every form, is how it is written: `the long id of the templateField` is `the templateField`. `the templateBackground` is libreXTalk's, for HyperCard's backgrounds. Kinds written in xTalk, such as `player`, have no template yet.

## Examples

```xtalk
set the style of the templateGraphic to "oval"
set the lineSize of the templateGraphic to 3
create graphic "Ring"
put the style of graphic "Ring" && the lineSize of graphic "Ring"
reset the templateGraphic
```

```output
oval 3
```

## Related

[`create`](create.command.md)
