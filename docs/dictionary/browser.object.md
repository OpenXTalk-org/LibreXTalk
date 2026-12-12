---
name: browser
type: object
layer: standard library, backend
status: partial
synonyms: browsers, browserDocumentLoadComplete
rules: PRT-11, PRT-15, JS-1, TL-5
compat: OpenXTalk Beyond and LiveCode browser widget (names as remembered; to check)
platforms: all
---

# browser

Shows a web page in its own context. A standard kind defined in the standard library with `part browser extends part`.

## Syntax

```syntax
create browser ["<name>"]
set the url of browser <b> to <web address>
set the htmlText of browser <b> to <html>
do <code> as javascript in browser <b>
```

## Description

A browser is one of libreXTalk's standard parts: the Tools palette's Browser makes one, and so does OpenXTalk's `create widget as "com.livecode.widget.browser"`, as its kind is that widget's (TL-5).

`url` loads a web page; `htmlText` shows HTML given directly. In a page given by `htmlText`, a link to a place in it (`<a href="#more">`) scrolls there (PRT-15). In a web page a browser part is a sandboxed frame: scripts run in it, but it can't reach the stack's page, its storage, or the stack. When a page has loaded, the part sends `browserDocumentLoadComplete` with its address.

`do <code> as javascript in browser <b>` runs JavaScript inside that page and puts the value of its last expression in `the result`. It works for pages given by `htmlText`; a page from another site can't be reached, as browsers keep sites apart. It reaches only that sandboxed page, so it needs no particular user level.

Not planned for the web page: `go back` and `go forward`, and reading the title of a page from another site, because a page may not steer or read another site's page in its frame. Not yet: native web views, where they will work.

## Examples

```xtalk
create browser "Web"
set the htmlText of browser "Web" to "<p>Hello</p>"
put the htmlText of browser "Web"
```

```output
<p>Hello</p>
```

## Related

[`player`](player.object.md), [`do`](do.command.md)
