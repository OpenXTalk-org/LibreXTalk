---
name: dataSheet
type: object
layer: object model, backend
status: partial
synonyms: pickList
rules: TBL-5
compat: MediaTalk
platforms: all
---

# dataSheet

Oracle Media Objects' table objects, as libreXTalk fields: a `dataSheet` is a table whose cells are edited, a `pickList` a table whose rows are chosen. Scripts name them as MediaTalk did: `dataSheet 1`, `pickList "Movies"`. Each is also a field, so `field` names it too.

## Syntax

```syntax
create dataSheet <name>
create pickList <name>
```

## Description

A pickList is what a list field with columns is, so it is one: `pickList` is not a second kind of control but a field made ready as a list, and every field rule applies to it. A new dataSheet is a field with the `table` style, [`mediaTalkAddressing`](mediaTalkAddressing.property.md) true, columns 100 pixels wide and rows 17 high, as in MediaTalk. A new pickList is the same with columns 150 wide, locked, a [list](listBehavior.property.md) with `multipleHilites` true (MediaTalk's `multiHilite`). MediaTalk's other names work on any field: `multiHilite` for multipleHilites, `hilitedRows` for the hilitedLine, `rowHeight` for the [`textHeight`](textHeight.property.md), `colWidth` (see [`tabStops`](tabStops.property.md)), and [`colNames`](colNames.property.md). MediaTalk's short `lst` isn't understood yet. A dataSheet's cells are edited in place on the page, with [`openCell`](openCell.message.md) and `closeCell`.

## Examples

```xtalk
create pickList "Movies"
put "Metropolis" & tab & "1927" & return & "Vertigo" & tab & "1958" into pickList "Movies"
set the hilitedRows of pickList "Movies" to 2
put the selectedText of pickList "Movies"
```

```output
Vertigo	1958
```

## Related

[`listBehavior`](listBehavior.property.md), [`tabStops`](tabStops.property.md)
