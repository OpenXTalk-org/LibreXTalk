---
name: url
type: keyword
layer: core syntax, engine, host
status: partial
synonyms: file:, binfile:
rules: URL-1 to URL-3, UNI-2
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

`file:` reads and writes text (UTF-8, Windows line endings read as plain line breaks; a file that starts with a byte order mark is read in the encoding the mark names, without the mark, UNI-2); `binfile:` reads and writes binary data as it is. `put ... after url` adds to the end. `file://` and `binfile://` forms work too, and in `xt` a leading `~` is the home folder.

**Permission (URL-3):** at the default user level (6) everything is allowed. When an educator lowers the level, a file the person chose in `answer file` or `ask file`, or any file in a folder chosen with `answer folder`, may still be read and written; any other file, and any web address (`http:`, `https:`), needs level 6.

In a web page, files are the ones the person picks, and the page keeps files scripts write in memory; web addresses are fetched within the browser's own rules (a site must allow other pages to read it). Not yet: web addresses in `xt`, `delete file`, and listing folders.

## Examples

```xtalk
-- In a program that can't read files, reading is an error try can catch.
try
  put url "file:notes.txt" into tText
catch e
  put "no file access here"
end try
```

```output
no file access here
```

```xtalk norun
answer file "Read which file?"
if it is not empty then put url ("file:" & it) into field "Text"
```

## Related

[`answer`](answer.command.md), [`userLevel`](userLevel.property.md), [`base64Encode`](base64Encode.function.md)
