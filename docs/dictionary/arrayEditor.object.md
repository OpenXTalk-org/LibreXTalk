---
name: arrayEditor
type: object
layer: standard library
status: partial
synonyms: arrayEditors, arrayData, hilitedElement, hiliteChanged, actionDoubleClick, xtTreeShow, xtTreeAt, xtTreeWith, xtTreeWithout
rules: TRV-1, TRV-2
compat: libreXTalk; LiveCode, OpenXTalk (the Tree View widget, com.livecode.widget.treeview)
platforms: all
---

# arrayEditor

A nested array shown as a tree, and edited: libreXTalk's stand-in for the Tree View widget of LiveCode and OpenXTalk. A standard kind defined in the standard library with `part arrayEditor extends field`, so every backend draws it as a list field.

## Syntax

```syntax
create arrayEditor [<name>]
set the arrayData of <arrayEditor> to <array>
the hilitedElement of <arrayEditor>
set the hilitedElement of <arrayEditor> to <keys joined by commas>
```

## Description

Each row is an element of `arrayData`, indented by its depth. An array's row has a triangle, ▸ folded or ▾ unfolded; any other element's row shows its key and, after a tab, its value's first line. Keys are in order: as numbers when they all are, otherwise as text.

- A click on an array's row unfolds or folds it. Any click chooses the row; when the choice changes, the arrayEditor gets `hiliteChanged`.
- `hilitedElement` is the chosen element's path of keys, joined by commas (`"a,k1"`). Setting it unfolds the arrays it is in (TRV-2).
- A double-click edits the key (left of the value column, or on an array's row) or the value, with `ask`, unless `readOnly` is true; then `actionDoubleClick` is sent with the path.
- Setting `arrayData` folds every array and chooses nothing.

The names are the Tree View widget's, from LiveCode's published documentation; a stack from LiveCode or OpenXTalk opens with its tree views as arrayEditors, and `create widget as "com.livecode.widget.treeview"` makes one. A key holding a comma can't be named in a path (a known limit).

## Examples

```xtalk
create arrayEditor "Data"
put 1 into tA["size"]
put "red" into tA["colors"][1]
set the arrayData of arrayEditor "Data" to tA
put the text of arrayEditor "Data"
```

```output
▸ colors
  size	1
```

## Related

[`field`](field.object.md), [`listBehavior`](listBehavior.property.md), [`OnLoad`](OnLoad.message.md)
