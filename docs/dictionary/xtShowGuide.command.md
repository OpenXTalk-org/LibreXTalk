---
name: xtShowGuide
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: GDE-2
compat:
platforms: all
---

# xtShowGuide

Opens the user guide in a window of its own: Help > User Guide in the web IDE.

## Syntax

```syntax
xtShowGuide
xtShowGuide <chapter>
```

## Description

The first time, it makes an ordinary stack named "User Guide", resizable and as large as fits up to 720 by 560, with a browser part, "Page", filling its card. The browser shows `guide.html`, the guide's chapters as one page, which sits beside the IDE's own page as `dictionary.html` does ([`xtShowDictionary`](xtShowDictionary.command.md)). After that it brings the stack to the front.

With a chapter's file name without `.md`, as `02-painting`, the page opens at that chapter.

## Examples

```xtalk
xtShowGuide "02-painting"
put the short name of this stack && the url of browser "Page"
```

```output
User Guide guide.html#02-painting
```

## Related

[`xtShowDictionary`](xtShowDictionary.command.md)
