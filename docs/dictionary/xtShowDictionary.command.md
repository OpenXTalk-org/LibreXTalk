---
name: xtShowDictionary
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: IDE-1, IDE-16, WIN-22
compat:
platforms: all
---

# xtShowDictionary

Opens the dictionary in a window of its own: Help > Dictionary in the web IDE.

## Syntax

```syntax
xtShowDictionary
xtShowDictionary <word>
```

## Description

The first time, it makes an ordinary stack named "Dictionary", resizable and as large as fits up to 760 by 560, with a browser part, "Page", filling its card and following the window as it is resized ([`xtStick`](xtStick.command.md)). The browser shows `dictionary.html`, the dictionary's page, which sits beside the IDE's own page wherever the IDE is served. After that it opens the stack again if it was closed and brings it to the front. Like the IDE's other stacks, its title bar is kept below the top of the screen ([`xtKeepOnScreen`](xtKeepOnScreen.command.md)).

With a word, the page shows the entries for that name.

A stack or add-on may call it, or handle it to show the dictionary its own way.

## Examples

```xtalk
xtShowDictionary
put the short name of this stack && the url of browser "Page"
```

```output
Dictionary dictionary.html
```

## Related

[`xtKeepOnScreen`](xtKeepOnScreen.command.md)
