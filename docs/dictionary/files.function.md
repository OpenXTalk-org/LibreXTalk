---
name: files
type: function
layer: engine, host
status: built
synonyms: folders, detailed files, detailed folders, long files, long folders, directories
rules: FLD-2, FLD-3, FLD-5
compat: HyperCard, LiveCode
platforms: all
---

# files

The files, or the folders, in a folder, one per line, sorted.

## Syntax

```syntax
the files
the folders
the detailed files
the detailed folders
files(<folder>)
folders(<folder>)
```

## Description

`the files` and `the folders` list the [`defaultFolder`](defaultFolder.property.md); `files(path)` and `folders(path)`, as in LiveCode 8, list another folder, a relative path starting in the default folder. Hidden files (names starting with a dot) are listed too; `.` and `..` never are. A folder that can't be listed gives empty, with `can't open directory` in `the result`.

Listing a folder needs user level 6, unless it is a folder the person chose with `answer folder` or one inside it (URL-3). In a web page, `the files` lists the files in a folder of the page's own store (VFS-1): at its top, those the person picked or dropped, saved stacks, and files scripts wrote there; `the folders` lists its folders, `preferences` and `support` among them from the start.

`the detailed files` and `the detailed folders` (also the older `the long files`) give one line per entry with eleven comma-separated items, as in LiveCode: the name, [URL-encoded](urlEncode.function.md) so a comma in it can't split the line; the size in bytes (empty for a folder); the resource fork's size; when it was created, last changed, last opened, and backed up, each in seconds like `the seconds`; the owner and group numbers; the permissions as three octal digits (`644`); and the classic Mac creator and type. What the system doesn't say is empty: `xt` fills in everything but the resource fork, the backup time, and the creator and type (and the owner, group, and permissions on Windows); a web page gives the size and, for files it picked or wrote, the time it did so. The order is as remembered from LiveCode's documentation (Provisional; check against OXT's).

A plain `files` without `the` or parentheses is still an ordinary variable.

`the directories` is another name for `the folders`, as in OpenXTalk (FLD-5).

## Examples

```xtalk norun
repeat for each line tName in the files
  if tName ends with ".txt" then put tName
end repeat
```

```xtalk norun
repeat for each line tLine in the detailed files
  put urlDecode(item 1 of tLine) && item 2 of tLine && "bytes"
end repeat
```

## Related

[`defaultFolder`](defaultFolder.property.md), [`there is a`](there-is.operator.md)
