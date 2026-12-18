---
name: defaultFolder
type: property
layer: engine, host
status: built
synonyms: directory, folder
rules: FLD-1, FLD-4
compat: HyperCard, LiveCode
platforms: all
---

# defaultFolder

The folder that relative paths start from.

## Syntax

```syntax
the defaultFolder
set the defaultFolder to <path>
```

## Description

A path that doesn't start at the top (with `/`, `~`, or a Windows drive such as `C:`) starts in the default folder: in `url "file:..."`, `open file`, `open stack`, `save stack ... as`, `there is a file`, `create folder`, and `start using file`. So after `set the defaultFolder to "~/Notes"`, `url "file:today.txt"` reads `~/Notes/today.txt`, and [`the files`](files.function.md) lists that folder.

It starts as the folder the program started in: where `xt` was run. Setting it to a folder that isn't there leaves it as it was and puts `can't open directory` in `the result`, as in LiveCode. A relative path given when setting it starts in the current default folder. Like other files, it needs user level 6, unless it is a folder the person chose with `answer folder` (URL-3).

In a web page, the default folder starts empty: the top of the page's own file store, which has folders as a disk does (VFS-1). `the directory` is the older name, from HyperCard and MetaCard.

`the folder` and `the directory` are the same property, as in OpenXTalk. A path with `.` or `..` is worked out before it is stored, so `set the folder to ".."` gives the parent folder (FLD-4). In the web page, folders are those of its own file store; in `xt` and the native app they are the computer's real folders, subject to the user level.

## Examples

```xtalk norun
set the defaultFolder to specialFolderPath("documents")
put the files
```

## Related

[`files`](files.function.md), [`specialFolderPath`](specialFolderPath.function.md), [`open`](open.command.md)
