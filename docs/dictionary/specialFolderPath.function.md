---
name: specialFolderPath
type: function
layer: standard library, host
status: built
synonyms:
rules: STR-7, IDE-2, VFS-2
compat: LiveCode
platforms: all
---

# specialFolderPath

Where the system keeps a kind of folder.

## Syntax

```syntax
specialFolderPath(<name>)
```

## Description

Names: `home`, `desktop`, `documents`, `downloads`, `temporary` (also `temp`), `preferences`, `support` (where programs keep their data: Application Support on macOS, `APPDATA` on Windows, `~/.local/share` on Linux), `fonts`, `applications` (also `apps`), and `engine` and `resources` (the program's own folder). Paths use forward slashes on every system and have no slash at the end. A name the program doesn't know gives empty. `xtVFS` is libreXTalk's own: where the page's own file store is, `/` in a web page and `/xtVFS` in the native apps, beside the real disk; `set the defaultFolder to specialFolderPath("xtVFS")` switches to it (VFS-2). In a web page `preferences` is `/preferences` and `support` `/support`, and in the native apps `/xtVFS/preferences` and `/xtVFS/support`: their files are kept in the browser's storage between visits (IDE-2); every other name gives empty there. Names are found whatever their case. The standard library asks the program it runs in (LIB-4). Names as remembered from LiveCode; its macOS four-letter codes and Windows folder numbers aren't read yet.

## Examples

```xtalk
put "[" & specialFolderPath("no such folder") & "]"
```

```output
[]
```

## Related

[`open`](open.command.md)
