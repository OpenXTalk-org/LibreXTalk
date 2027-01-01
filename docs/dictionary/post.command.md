---
name: post
type: command
layer: core syntax, engine, host
status: built
synonyms:
rules: URL-13, URL-14
compat: LiveCode, OpenXTalk
platforms: all
---

# post

Sends data to a web address and puts the answer in `it`.

## Syntax

```syntax
post <data> to url <address>
```

## Description

Sends the data as a web page's form does, and waits for the answer. `the result` is empty when it worked; otherwise it starts with "error" and says why, and `it` is empty. Encode what goes into a form with [`urlEncode`](urlEncode.function.md).

The data is sent as `application/x-www-form-urlencoded` unless [`the httpHeaders`](httpHeaders.property.md) has another `Content-Type`.

It needs what [`url`](url.keyword.md) needs for a web address.

## Examples

```xtalk norun
post "name=" & urlEncode("Ada L") to url "https://example.org/form"
if the result is empty then put it else answer the result
```

## Related

[`url`](url.keyword.md), [`httpHeaders`](httpHeaders.property.md), [`urlEncode`](urlEncode.function.md)
