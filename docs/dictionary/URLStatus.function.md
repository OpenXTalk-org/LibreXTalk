---
name: URLStatus
type: function
layer: engine, host
status: built
synonyms: libURLStatus
rules: URL-17, URL-19
compat: LiveCode, OpenXTalk
platforms: all
---

# URLStatus

How far a web address in the background is.

## Syntax

```syntax
the URLStatus of <address>
URLStatus(<address>)
```

## Description

| Status | Meaning |
|---|---|
| empty | never loaded, or unloaded |
| `requested` | asked for; nothing has come yet |
| `loading,<bytes>,<total>` | coming; the total is empty if the site doesn't say |
| `cached` | here: `url` gives it |
| `downloaded`, `uploaded` | the file is saved, or sent |
| `error`, `timeout` | it failed: see [`urlErrorData`](urlErrorData.function.md) |

OpenXTalk also has `queued`, `contacted`, and `uploading,...`, which libreXTalk doesn't use: requests don't wait for one another, and how much has been sent isn't known.

## Examples

```xtalk
put the URLStatus of "https://example.org/" is empty
```

```output
true
```

## Related

[`load`](load.command.md), [`urlSetStatusCallback`](urlSetStatusCallback.command.md)
