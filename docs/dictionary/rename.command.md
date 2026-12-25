---
name: rename
type: command
layer: engine, host
status: built
synonyms:
rules: SYS-2
compat: LiveCode, OpenXTalk
platforms: all
---

# rename

Gives a file or folder a new name, a new place, or both.

## Syntax

```syntax
rename [file | folder | directory] <path> to <new path>
```

## Description

**A file already at the new path is written over without asking, and what was in it is gone.** That is so on macOS and Linux, and among a web page's own files. On Windows the rename fails instead. To be safe on every system, check first with `there is a file`.

A path that doesn't start at the top starts in the `defaultFolder`. The word `file`, `folder`, or `directory` is for the reader: whatever is at the path is renamed. The new path's folder must be there already, and both paths must be on the same disk. A folder goes with everything in it; it can take the place of an empty folder on macOS and Linux, never of one with something in it.

When it can't be done, `the result` is "can't rename file" and the script goes on; it is empty when it worked. It needs the permission `delete file` needs, for both paths.

In a web page it renames the page's own files; in the native apps, files on the disk or the page's own, but not from one to the other.

## Examples

```xtalk norun
put "draft.txt" into tOld
put "final.txt" into tNew
if there is a file tNew then
  answer "There is a file named" && tNew && "already."
else
  rename file tOld to tNew
  if the result is not empty then answer the result
end if
```

## Related

[`delete`](delete.command.md), [`create`](create.command.md), [`tempName`](tempName.function.md), [`defaultFolder`](defaultFolder.property.md), [`result`](result.function.md)
