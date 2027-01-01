---
name: urlFtpUpload
type: command
layer: engine, host
status: built
synonyms: libURLftpUpload
rules: URL-19
compat: LiveCode, OpenXTalk
platforms: all
---

# urlFtpUpload

Sends data to an ftp address, in the background.

## Syntax

```syntax
urlFtpUpload <data>, <address> [, <message>]
```

## Description

The message gets the address and its [`URLStatus`](URLStatus.function.md), `uploaded` or `error`. An `http` address gets it as `put ... into url` sends it. A web page can't use ftp.

## Examples

```xtalk norun
urlFtpUpload field "Notes", "ftp://me:secret@example.org/notes.txt", "sent"
```

## Related

[`urlFtpUploadFile`](urlFtpUploadFile.command.md), [`url`](url.keyword.md)
