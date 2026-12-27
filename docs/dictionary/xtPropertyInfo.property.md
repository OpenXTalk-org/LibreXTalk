---
name: xtPropertyInfo
type: property
layer: object model
status: built
synonyms:
rules: IDE-5, IDE-25
compat:
platforms: all
---

# xtPropertyInfo

An object's properties, for an IDE: one a line, each its name as written, its type, and `settable` or `readonly`, a tab between. Read-only.

## Syntax

```syntax
the xtPropertyInfo of <object>
```

## Description

The lines are the object's `name` and `id`, its `rect` (not a card's), the properties its kind declares in the standard library, those of a scripted kind it belongs to, and the ones the engine works out or keeps only once they are set (`behavior`, `layer`, a group's `radioBehavior`, ...), then its colors, patterns, gradients, and effects. The type is `text`, `boolean`, `integer`, `number`, `color`, `rect`, `array`, `lines` (text of several lines), `file` (a path or web address), or `data` (bytes that aren't text), so an inspector can choose how to edit each.

## Examples

```xtalk
create stack "Info"
go stack "Info"
create button "One"
set the itemDelimiter to tab
put item 1 of line 2 of the xtPropertyInfo of button "One" && item 3 of line 2 of the xtPropertyInfo of button "One"
```

```output
id readonly
```

## Related

[`xtShowInspector`](xtShowInspector.command.md), [`properties`](properties.property.md)
