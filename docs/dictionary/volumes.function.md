---
name: volumes
type: function
layer: engine, host
status: built
synonyms: drives
rules: SYS-6
compat: LiveCode, OpenXTalk
platforms: all
---

# volumes

The names of the disks in use, one per line.

## Syntax

```syntax
the volumes
volumes()
the drives
drives()
```

## Description

On macOS these are the disks' names, the startup disk's first; as in OpenXTalk, the parts of the startup disk that macOS keeps for itself, such as `Preboot`, are listed too, though the Finder doesn't show them. On Windows they are the drive letters with a colon, such as `C:`; and on Linux, whose disks have no names of their own, the folders they are at, such as `/` and `/media/usb`.

It is empty in a web page: a browser doesn't tell a page what disks there are.

## Examples

```xtalk norun
put the volumes
```

```output
Macintosh HD
VM
Preboot
Data
Backup
```

## Related

[`diskSpace`](diskSpace.function.md), [`files`](files.function.md)
