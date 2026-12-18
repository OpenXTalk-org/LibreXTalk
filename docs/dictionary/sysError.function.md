---
name: sysError
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# sysError

The operating system's error number from the last file request: `errno` on Unix, `GetLastError` on Windows, 0 when it worked.

## Syntax

```
the sysError
sysError()
```

## Description

When a command that asks the system for something fails, such as `delete file` or writing to a `file:` url, `the result` says what went wrong in words, and `the sysError` gives the system's own number for it. Check `the result` first: the number means a failure only when the result isn't empty.

In `xt` it is kept for files and folders; processes and sockets don't set it yet. A web page has no operating system to ask, so there it is always 0.

## Examples

```xtalk
put the sysError
```

```output
0
```

## Related

[`result`](result.function.md)
