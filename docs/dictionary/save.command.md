---
name: save
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-6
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

`.xtstack.html` is the text form: a web page with one `xt-` element per object. Saving again without `as` reuses the stack's file name.

## Examples

```xtalk norun
save this stack as "demo.xtstack.html"
```

## Related

[`open`](open.command.md)
