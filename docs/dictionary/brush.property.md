---
name: brush
type: property
layer: engine
status: partial
synonyms: brushColor, penColor, eraser, spray, centered, multiple, brushPattern, penPattern
rules: PNT-4
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# brush

The paint tools' settings: which brush, which colors, and how shapes are drawn. A tools palette sets them, and the paint tools will use them.

## Syntax

```syntax
the brush
set the brush to <number>
the brushColor
the penColor
```

## Description

These belong to no object: they are the settings of the program. `the lineSize`, `the filled`, `the polySides`, and `the roundRadius` without `of` are settings too; with `of`, they are a graphic's own ([`lineSize`](lineSize.property.md)).

| setting | default | what it may be |
|---|---|---|
| `brush` | 8 | a built-in brush, 1 to 35, or an image's id |
| `brushColor` | 255,255,255 | a color |
| `penColor` | 0,0,0 | a color |
| `lineSize` | 1 | a number 0 or above |
| `eraser` | 2 | a built-in brush or an image's id |
| `spray` | 34 | a built-in brush or an image's id |
| `filled` | true | true or false |
| `polySides` | 4 | a whole number from 3 to 50 |
| `roundRadius` | 15 | a number 0 or above |
| `centered` | false | true or false |
| `multiple` | false | true or false |
| `brushPattern`, `penPattern` | empty | an image's id, or empty |

The defaults are as observed in OpenXTalk (2026-12-09). Setting one to something it may not be is an error, and it stays as it was. The paint tools don't use them yet: they are remembered for scripts and palettes.

## Examples

```xtalk
set the brushColor to "red"
set the lineSize to 3
put the brushColor && the lineSize && the brush
```

```output
red 3 8
```

## Related

[`choose`](choose.command.md), [`lineSize`](lineSize.property.md)
