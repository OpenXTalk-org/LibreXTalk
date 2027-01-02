---
name: dataGrid
type: object
layer: standard library
status: partial
synonyms: dataGrids
rules: DGR-1, DGR-2, DGR-3, DGR-4, DGR-5, DGR-6, DGR-7, DGR-8, DGR-9, DGR-10, DGR-11, DGR-12, DGR-13, DGR-14, DGR-15, DGR-16, DGR-17, DGR-18, DGR-19, DGR-20, DGR-21, DGR-22, DGR-23, DGR-24
compat: LiveCode, OpenXTalk (the DataGrid)
platforms: all
---

# dataGrid

A list of records, each shown by a copy of a group you design: a stand-in for LiveCode's DataGrid. A grid is a form, whose rows may differ in height, or a table of columns.

## Syntax

```syntax
create dataGrid [<name>]
set the dgData of <grid> to <array of records>
the dgProp[<setting>] of <grid>
the dgHilitedLine of <grid>
```

## Description

A stack from LiveCode or OpenXTalk opens with its grids live, their scripts and templates unchanged, if, for a form, the row template is in the same file. Any other grid comes in as a table field holding its data.

Only the rows in view are made, and they are used again on scrolling, so a grid of thousands of records opens as fast as a short one (DGR-3). A row's script gets:

- `FillInData` with the record, to fill its controls, and `LayoutControl` with its rect, to place them (DGR-4). Coming back into view unchanged, it isn't filled again (DGR-6).
- With `dgProp["fixed row height"]` false, a form's row is as high as `LayoutControl` leaves it, so one with more text can be higher (DGR-16).
- `dgHilite`, a property set to true or false as it is chosen or not.
- In it, `the dgLine of me` is its place, `the dgIndex of me` its record, and `the dgControl of me` the grid.

| | |
|---|---|
| Records | `dgData`, `dgText`, `dgDataOfLine[n]`, `dgDataOfIndex[n]`, `dgNumberOfLines`, `dgIndexes` |
| Commands | `AddData`, `AddLine`, `DeleteLine`, `DeleteIndex`, `SetDataOfLine`, `SetDataOfIndex`, `RefreshLine`, `RefreshIndex`, `RefreshList`, `ResetList`, `FindLine`, `FindIndex`, `ScrollLineIntoView`, `ScrollIndexIntoView` |
| Choosing | `dgHilitedLine`, `dgHilitedLines`, `dgHilitedIndex`, `dgHilitedIndexes` |
| Scrolling | `dgVScroll`, `dgHScroll`, `dgFormattedHeight`, `dgRectOfLine[n]`, `dgVisibleLines` |
| Columns of a table | `dgColumnWidth["Name"]`, `dgColumnMinWidth`, `dgColumnMaxWidth`, `dgColumnLabel`, `dgColumnAlignment`, `dgColumnVisible`, `dgColumnIsEditable`, `dgColumnIsResizable`, `dgColumnSortType`, `dgColumnSortDirection` |
| Editing | `EditCell "Name", 2`, `EditCellOfIndex`, `EditFieldText`, and the messages `EditValue`, `CloseFieldEditor`, `ExitFieldEditor` |
| Dragging rows | `dgEditMode`, `SetLineOfIndex`, `dgProp["edit mode reorder control"]`, and the messages `EditModeReorderStarted`, `EditModeReorderCompleted`, and `GetEditModeReorderControl` |
| Deleting rows by hand | `dgEditMode`, `EditModeShowActionControlForIndex`, `EditModeHideActionControl`, `dgProp["edit mode action select control"]` and `["edit mode action control"]`, and the messages in the text below |
| Swiping rows | `dgProp["enable swipe"]`, `["left swipe control"]`, `["right swipe control"]`, `RowSwipeShowControlForIndexAndSide`, `RowSwipeHideControl`, and the messages in the text below |
| Sorting | `dgProp["sort by column"]`, `SortByColumn`, `SortDataByKey` |
| Settings | `dgProp["row template"]`, `["show vscrollbar"]`, `["show hscrollbar"]`, and the others |

`dgProp` of a setting never set gives what the grid does without it. The [Inspector](xtShowInspector.command.md) has the settings, and those of a table's columns, one at a time (DGR-19).

Commands go to the grid: `dispatch "AddData" to group "G" with tRecord`. In a row's script they can be called by name. Choosing a line by hand sends the grid `selectionChanged`, which its card or stack may handle, with `the target` the grid; a script choosing one scrolls it into view and sends nothing (DGR-7). `dgText` has a line a record, with tabs between its values (DGR-9). What isn't built says so (DGR-5).

The Tools palette's Data Grid puts a table on the card (DGR-17), and its Grid Form a form (DGR-18): a right click on the form, with the pointer tool, has Edit Row Template, to design its row, and Refresh Rows, to see the change. A table has the `style` `table` and a line for each column in `dgProp["columns"]`; `dgText[true]` names them from its first line if there are none. A click on a name in the header sorts by it, and another turns the order around. Each cell is a field, or a copy of the row template's control with the column's name, which gets `FillInData` with the value.

A double-click on a cell edits it, unless `dgColumnIsEditable` of its column or `dgProp["allow editing"]` is false. Return or a click elsewhere keeps what was typed, Tab keeps it and goes on to the next cell, and Escape leaves the cell as it was. The cell gets `CloseFieldEditor` with the field, and a handler that returns `"cancel"` keeps the old value. The line after a name in the header can be dragged to make its column wider.

`set the dgEditMode of g to true` puts a handle at the right of each row, to drag it to another line (DGR-20). The other rows make way, and near the top or bottom the grid scrolls. The record keeps its index. As the drag starts, the grid gets `EditModeReorderStarted` with the index and its line. Once it is dropped, the grid gets `EditModeReorderCompleted` with the index, the line it was at, and the line it is at now. A table sorted by a column isn't any more. `dgProp["edit mode reorder control"]` names a control to use as the handle, or is empty for none, and a row's script can answer `GetEditModeReorderControl` with one, or with empty. Rows of different heights can't be dragged. LiveCode has this for forms only.

In a form, edit mode also puts a red control at the left of each row (DGR-22). A click on it brings up a Delete button at the right, which deletes the record; a click elsewhere puts that away. `dgProp["edit mode action select control"]` and `dgProp["edit mode action control"]` name other controls for the two, or are empty for none, and a row's script can answer `GetEditModeActionSelectControl` and `GetEditModeActionControl` instead. The row's script gets `EditModeActionSelectControlClicked` and `EditModeActionControlClicked` with what was clicked, and does something else by handling them, and `EditModeActionControlHidden` when a click put the button away. A script shows it with `EditModeShowActionControlForIndex` and the index, and hides it with `EditModeHideActionControl`.

With `dgProp["enable swipe"]` true and the list refreshed, a form's row can be swiped sideways (DGR-23): it uncovers a Delete button at the side it leaves, which deletes the record, and a click elsewhere puts the row back. A short swipe springs back. `dgProp["left swipe control"]` and `dgProp["right swipe control"]` name other controls, or are empty for no swiping that way, and a row's script can answer `GetLeftSwipeControl` and `GetRightSwipeControl` instead. The row's script gets `RowSwipedRight` or `RowSwipedLeft`, then `RowLeftSwipeControlClicked` or `RowRightSwipeControlClicked` with what was clicked, and does something else by handling them; and `RowLeftSwipeControlHidden` or `RowRightSwipeControlHidden` when a click put it away. The left control is the one a swipe to the right uncovers. A script shows one with `RowSwipeShowControlForIndexAndSide`, the index, and `"left"` or `"right"`, and hides it with `RowSwipeHideControl`. Tables don't swipe, nor does a form in edit mode.

Older stacks start the drag themselves: they set `dgTrackDragReorder[index]` to true in `dragStart`, and get `DragReorderDrop` with the index, its line, and the line it was dropped on. They move it with `SetLineOfIndex index, line` and `RefreshList` (DGR-21).

A table takes its colors from the stack, so it is light or dark as [`the stackAppearance`](stackAppearance.property.md) says. `dgProp` sets others: `"row color"`, `"alternate row color"`, `"hilite color"`, and `"header background color"`, on which the names are black or white, whichever can be read.

## Examples

```xtalk
create dataGrid "People"
put the long id of it into g
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "Name" & tab & "Age" & return & "Cy" & tab & "50" & return & "Ann" & tab & "34"
set the dgColumnSortType["Age"] of g to "numeric"
set the dgProp["sort by column"] of g to "Age"
put the dgText of g
```

```output
Ann	34
Cy	50
```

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
