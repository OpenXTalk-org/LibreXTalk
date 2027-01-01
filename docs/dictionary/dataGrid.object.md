---
name: dataGrid
type: object
layer: standard library
status: partial
synonyms: dataGrids
rules: DGR-1, DGR-2, DGR-3, DGR-4, DGR-5, DGR-6, DGR-7, DGR-8, DGR-9
compat: LiveCode, OpenXTalk (the DataGrid)
platforms: all
---

# dataGrid

A list of records, each shown by a copy of a group you design: a stand-in for LiveCode's DataGrid. Forms work; tables (columns, headers, sorting, editing cells) don't yet.

## Syntax

```syntax
create dataGrid [<name>]
set the dgData of <grid> to <array of records>
the dgProp[<setting>] of <grid>
the dgHilitedLine of <grid>
```

## Description

A stack from LiveCode or OpenXTalk opens with its form grids live, its scripts and templates unchanged, if the row template is in the same file and all rows have one height. Any other grid comes in as a table field holding its data.

Only the rows in view are made, and they are used again on scrolling, so a grid of thousands of records opens as fast as a short one (DGR-3). A row's script gets:

- `FillInData` with the record, to fill its controls, and `LayoutControl` with its rect, to place them (DGR-4). Coming back into view unchanged, it isn't filled again (DGR-6).
- `dgHilite`, a property set to true or false as it is chosen or not.
- In it, `the dgLine of me` is its place, `the dgIndex of me` its record, and `the dgControl of me` the grid.

| | |
|---|---|
| Records | `dgData`, `dgText`, `dgDataOfLine[n]`, `dgDataOfIndex[n]`, `dgNumberOfLines`, `dgIndexes` |
| Commands | `AddData`, `AddLine`, `DeleteLine`, `DeleteIndex`, `SetDataOfLine`, `SetDataOfIndex`, `RefreshLine`, `RefreshIndex`, `RefreshList`, `ResetList`, `FindLine`, `FindIndex`, `ScrollLineIntoView`, `ScrollIndexIntoView` |
| Choosing | `dgHilitedLine`, `dgHilitedLines`, `dgHilitedIndex`, `dgHilitedIndexes` |
| Scrolling | `dgVScroll`, `dgHScroll`, `dgFormattedHeight`, `dgRectOfLine[n]`, `dgVisibleLines` |
| Settings | `dgProp["row template"]`, `["show vscrollbar"]`, `["show hscrollbar"]`, and the others |

Commands go to the grid: `dispatch "AddData" to group "G" with tRecord`. In a row's script they can be called by name. Choosing a line by hand sends the grid `selectionChanged`; a script choosing one scrolls it into view and sends nothing (DGR-7). `dgText` has a line a record, with tabs between its values (DGR-9). What isn't built says so (DGR-5).

## Examples

```xtalk
create dataGrid "Names"
put "Ada" into tData[1]["name"]
put "Bob" into tData[2]["name"]
set the dgData of dataGrid "Names" to tData
put the dgNumberOfLines of dataGrid "Names"
put the dgDataOfLine[2] of dataGrid "Names" into tRecord
put tRecord["name"]
```

```output
2
Bob
```

## Related

[`dataSheet`](dataSheet.object.md), [`group`](group.object.md), [`behavior`](behavior.property.md)
