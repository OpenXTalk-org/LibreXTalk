---
name: tempName
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-4
compat: LiveCode, OpenXTalk
platforms: all
---

# tempName

The path of a file that doesn't exist yet, in the system's folder for temporary files.

## Syntax

```syntax
the tempName
tempName()
```

## Description

Each use gives another path. It makes no file: write to the path to make one, and delete it when you are done.

In a web page the path is among the page's own files, which last as long as the page.

## Examples

```xtalk norun
put the tempName into tPath
put "some notes" into url ("file:" & tPath)
put url ("file:" & tPath)
delete file tPath
```

```output
some notes
```

## Related

[`rename`](rename.command.md), [`specialFolderPath`](specialFolderPath.function.md), [`delete`](delete.command.md)
