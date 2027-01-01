---
name: load
type: command
layer: core syntax, engine, host
status: built
synonyms:
rules: URL-17, URL-18
compat: LiveCode, OpenXTalk
platforms: all
---

# load

Fetches a web address in the background and keeps what comes.

## Syntax

```syntax
load [url] <address> [with message <name>]
```

## Description

The script goes on at once. When the address has come, or can't, the message goes to the object whose script ran `load`, with the address and its [`URLStatus`](URLStatus.function.md): `cached`, `error`, or `timeout`. After `cached`, [`url`](url.keyword.md) gives what came without asking the site again, until [`unload`](unload.command.md).

Loading an address that is still on its way leaves an error in `the result`; one that is here already sends its message at once. In a web page, the site must allow pages to read it.

## Examples

```xtalk norun
on mouseUp
  load url "https://example.org/news.txt" with message "newsCame"
end mouseUp

on newsCame pAddress, pStatus
  if pStatus is "cached" then put url pAddress into field "News"
  else answer urlErrorData(pAddress)
end newsCame
```

## Related

[`unload`](unload.command.md), [`URLStatus`](URLStatus.function.md), [`cachedURLs`](cachedURLs.function.md), [`urlDownloadToFile`](urlDownloadToFile.command.md)
