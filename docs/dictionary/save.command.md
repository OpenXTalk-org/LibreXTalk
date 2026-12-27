---
name: save
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-6, SFM-10, URL-8, OXT-20, WID-4
compat: LiveCode
platforms: all
---

# save

Saves a stack to a file. The host chooses the format from the file name.

## Syntax

```syntax
save <stack> [as <path>]
```

## Description

At a restricted user level, saving to a new file (`save ... as`) needs the same permission as `url`: a file the person chose, or level 6 (URL-8). Saving a stack back to its own file is always allowed.

`.xtstack.html` is the text form: a web page with one `xt-` element per object. Saving again without `as` reuses the stack's file name.

A name ending in `.livecode`, `.oxtstack`, or `.rev` saves in OpenXTalk's binary format (8100), which OpenXTalk and LiveCode open (OXT-20). Parts libreXTalk stands in for widgets with, such as `svgIcon` and `piano`, are saved as those widgets, with what their [`OnSave`](OnSave.message.md) gives (WID-4). Lines that `play` with an instrument become [`playPMD`](playPMD.command.md), which needs the General Music library there (OXT-35). What OpenXTalk's format can't hold, such as libreXTalk's own kinds of part, is left out, and the host gets a warning for each; `the result` stays empty.

When the stack can't be saved, the script goes on: `the result` says why, and the host gets a warning. After a save that worked, `the result` is empty (SFM-10, as MetaCard's and LiveCode's scripts check it).

## Examples

```xtalk norun
save this stack as "demo.xtstack.html"
if the result is not empty then answer "Not saved:" && the result
save this stack as "for OpenXTalk.oxtstack"
```

## Related

[`open`](open.command.md), [`OnSave`](OnSave.message.md)
