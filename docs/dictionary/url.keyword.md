---
name: url
type: keyword
layer: core syntax, engine, host
status: partial
synonyms: file:, binfile:
rules: URL-1 to URL-3, URL-10, URL-11, UNI-2
compat: LiveCode
platforms: all
---

# url

A file or web address used as a container: read with `url`, written with `put ... into url`.

## Syntax

```syntax
url "file:<path>"
url "binfile:<path>"
put <value> into | after url "file:<path>"
```

## Description

`file:` reads and writes text (UTF-8, Windows line endings read as plain line breaks; a file that starts with a byte order mark is read in the encoding the mark names, without the mark, UNI-2); `binfile:` reads and writes binary data as it is. `put ... after url` adds to the end. A `file:` or `binfile:` url that can't be read or written isn't an error: reading it gives empty, and `the result` is "can't open file", as in OpenXTalk (URL-10); `the result` is empty when it worked, [`sysError`](sysError.function.md) has the system's number, and a warning to the program says why in plain words (URL-11). `file://` and `binfile://` forms work too, and in `xt` a leading `~` is the home folder.

**Permission (URL-3):** at the default user level (6) everything is allowed. When an educator lowers the level, a file the person chose in `answer file` or `ask file`, or any file in a folder chosen with `answer folder`, may still be read and written; any other file, and any web address (`http:`, `https:`), needs level 6.

In a web page, files are the ones the person picks, and the page keeps files scripts write in memory; web addresses are fetched within the browser's own rules (a site must allow other pages to read it). Not yet: web addresses in `xt`, `delete file`, and listing folders.

## Examples

```xtalk
-- A file that can't be read is empty, and the result says so.
put url "file:notes.txt" into tText
if the result is not empty then put the result
```

```output
can't open file
```

```xtalk norun
answer file "Read which file?"
if it is not empty then put url ("file:" & it) into field "Text"
```

## Related

[`answer`](answer.command.md), [`userLevel`](userLevel.property.md), [`base64Encode`](base64Encode.function.md)
