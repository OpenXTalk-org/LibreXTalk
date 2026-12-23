---
name: xtFlatTemplates
type: command
layer: standard library
category: ide
status: built
rules: PRT-23
compat:
platforms: all
---

# xtFlatTemplates

Makes new fields, graphics, images, and groups start flat, as the IDE does when it starts.

## Syntax

```syntax
xtFlatTemplates
```

## Description

Sets the `threeD` of the [`templateField`](templateButton.object.md), `templateGraphic`, `templateImage`, and `templateGroup` to false, so new ones made with a tool or with `create` come out flat. Buttons keep their `threeD`, so a rectangle button is still beveled. The IDE runs it when it starts. Outside the IDE, new parts keep OpenXTalk's own default, `threeD` true; `reset the templateField` puts one back.

## Examples

```xtalk
xtFlatTemplates
create field "Notes"
create button "Go"
put the threeD of field "Notes" && the threeD of button "Go"
```

```output
false true
```

## Related

[`threeD`](threeD.property.md), [`templateField`](templateButton.object.md)
