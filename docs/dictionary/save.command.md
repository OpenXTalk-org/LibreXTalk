---
name: save
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-6, SFM-10, URL-8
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

When the stack can't be saved, the script goes on: `the result` says why, and the host gets a warning. After a save that worked, `the result` is empty (SFM-10, as MetaCard's and LiveCode's scripts check it).

## Examples

```xtalk norun
save this stack as "demo.xtstack.html"
if the result is not empty then answer "Not saved:" && the result
```

## Related

[`open`](open.command.md)
