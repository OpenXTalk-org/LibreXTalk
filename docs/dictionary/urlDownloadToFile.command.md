---
name: urlDownloadToFile
type: command
layer: engine, host
status: built
synonyms: libURLDownloadToFile
rules: URL-19
compat: LiveCode, OpenXTalk
platforms: all
---

# urlDownloadToFile

Saves a web address as a file, in the background.

## Syntax

```syntax
urlDownloadToFile <address>, <path> [, <message>]
```

## Description

What comes goes straight to the disk, so a large file needs no memory. It is written beside the file, with `.download` after its name, and takes the file's name only when all of it is there: a failed download leaves an older file as it was. The message gets the address and its [`URLStatus`](URLStatus.function.md), `downloaded` or `error`. In a web page, the file is in the page's own store.

## Examples

```xtalk norun
on mouseUp
  urlDownloadToFile "https://example.org/map.png", "map.png", "mapCame"
end mouseUp

on mapCame pAddress, pStatus
  put pStatus
end mapCame
```

## Related

[`load`](load.command.md), [`unload`](unload.command.md), [`urlSetStatusCallback`](urlSetStatusCallback.command.md)
