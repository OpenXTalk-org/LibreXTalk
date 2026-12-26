---
name: tabStops
type: property
layer: object model, backend
status: partial
synonyms: tabWidths, tabAlign, colWidth
rules: TBL-1, TBL-5
compat: LiveCode, OpenXTalk, MediaTalk
platforms: all
---

# tabStops

Where a field's columns start: each tab stop is a number of pixels from the field's left edge, separated by commas. Applies to: fields.

## Syntax

```syntax
set the tabStops of <field> to <pixels, ...>
set the tabWidths of <field> to <widths, ...>
set the tabAlign of <field> to {left | center | right}, ...
set the colWidth of <field> to <pixels>
```

## Description

Text in a field with tab stops is cut into columns at its tab characters. A stop less than the one before is measured from it: `20,100,30` puts stops at 20, 100 and 130. Past the last stop, the last column's width repeats across the field, so `100` makes a column every 100 pixels. Empty is no columns.

`the tabWidths` are the columns' widths instead, as OpenXTalk has them: setting `50,50,80` sets the tabStops to `50,100,180`. `the tabAlign` aligns each column's text. `the colWidth`, MediaTalk's name, makes every column that wide (one tab stop) and reads the first column's width.

A locked field is drawn with its cells at the stops, and with [`hGrid`](hGrid.property.md) and `vGrid` lines; an unlocked one stays a text box, its tabs every first stop, until editing cells is built.

A line of a field may have its own (PAR-12): `set the tabStops of line 2 of field "F" to "40,90"`. The first of them spaces all the line's tabs for now, where OpenXTalk uses each one.

## Examples

```xtalk
create field "Prices"
set the tabStops of field "Prices" to "20,100,30"
put the tabStops of field "Prices"
put the tabWidths of field "Prices"
```

```output
20,100,30
20,80,30
```

## Related

[`hGrid`](hGrid.property.md), [`style`](style.property.md)
