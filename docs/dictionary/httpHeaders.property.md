---
name: httpHeaders
type: property
layer: engine
status: built
synonyms:
rules: URL-14
compat: LiveCode, OpenXTalk
platforms: all
---

# httpHeaders

Headers to send with each request to a web address.

## Syntax

```syntax
set the httpHeaders to <lines>
the httpHeaders
```

## Description

One header a line, as `Name: value`. They are added to the usual ones, and replace those of the same name. They stay set until changed, for every site, so empty it after sending a password or a key.

In a web page, the browser doesn't let a script set some headers, such as `Host` and `Cookie`.

## Examples

```xtalk
set the httpHeaders to "Accept: application/json"
put the httpHeaders
```

```output
Accept: application/json
```

## Related

[`post`](post.command.md), [`url`](url.keyword.md)
