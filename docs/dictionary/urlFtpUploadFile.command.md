---
name: urlFtpUploadFile
type: command
layer: engine, host
status: built
synonyms: libURLftpUploadFile
rules: URL-19
compat: LiveCode, OpenXTalk
platforms: all
---

# urlFtpUploadFile

Sends a file to an ftp address, in the background.

## Syntax

```syntax
urlFtpUploadFile <path>, <address> [, <message>]
```

## Description

As [`urlFtpUpload`](urlFtpUpload.command.md), with the file read as it is sent, so a large one needs no memory.

## Examples

```xtalk norun
urlFtpUploadFile "map.png", "ftp://me:secret@example.org/map.png"
```

## Related

[`urlFtpUpload`](urlFtpUpload.command.md)
