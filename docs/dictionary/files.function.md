---
name: files
type: function
layer: engine, host
status: built
synonyms: folders
rules: FLD-2
compat: HyperCard, LiveCode
platforms: all
---

# files

The files, or the folders, in a folder, one per line, sorted.

## Syntax

```syntax
the files
the folders
files(<folder>)
folders(<folder>)
```

## Description

`the files` and `the folders` list the [`defaultFolder`](defaultFolder.property.md); `files(path)` and `folders(path)`, as in LiveCode 8, list another folder, a relative path starting in the default folder. Hidden files (names starting with a dot) are listed too; `.` and `..` never are. A folder that can't be listed gives empty, with `can't open directory` in `the result`.

Listing a folder needs user level 6, unless it is a folder the person chose with `answer folder` or one inside it (URL-3). In a web page, `the files` lists every file the page knows: those the person picked or dropped, those scripts wrote, and saved stacks; there are no folders.

A plain `files` without `the` or parentheses is still an ordinary variable. Not yet: `the detailed files` (sizes and dates).

## Examples

```xtalk norun
repeat for each line tName in the files
  if tName ends with ".txt" then put tName
end repeat
```

## Related

[`defaultFolder`](defaultFolder.property.md), [`there is a`](there-is.operator.md)
