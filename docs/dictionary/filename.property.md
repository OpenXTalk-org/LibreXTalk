---
name: filename
type: property
layer: object model
status: built
synonyms:
rules: SFM-6, IMG-22, MED-5, MED-6, MED-9, MED-10
compat: HyperCard, LiveCode
platforms: all
---

# filename

A stack's file (set by save and open, not saved in the file), or the file an image shows, or a clip or player plays: a path or a web address. Applies to: stacks, images, players, audioClips, videoClips.

An image's file can be any picture the page shows, and a QuickDraw picture (`.pict` or `.pct`), which the page fetches and shows as PNG; a page opened from disk can't fetch one, so [`import`](import.command.md) it there.

An image or a clip is either linked (it has a `filename`) or embedded (its `text`, or an image's `svgXML`), never both (MED-6). Setting a `filename` removes what was embedded, and embedding something, by setting the `text`, importing, or painting, removes the `filename`. Setting the `filename` to empty leaves an embedded picture or sound alone. To embed a linked file, use [`embed`](embed.command.md); [`reference`](reference.command.md) links to a file after checking it.

A relative path of an image or a player (`art/logo.png`) is looked for from [`the defaultFolder`](defaultFolder.property.md), then from the folder the stack is saved in, as in OpenXTalk (MED-10), so pictures kept beside a stack move with it. In a web page it is a file a script wrote or the person picked, else a file beside the page.

A linked clip's relative path is from the defaultFolder only. Its file is read each time it is played, and a web page can only read a web address whose site allows it. A linked clip isn't saved in OpenXTalk's format, which has no place for one; `the result` says so.

## Syntax

```syntax
the filename of <object>
set the filename of <object> to <value>
```

## Examples

```xtalk
create image "I"
set the filename of image "I" to "logo.png"
put the filename of image "I"
```

```output
logo.png
```
