---
name: prepare image
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtPrepareImage, xtPrepareImageFile
rules: IMG-7
compat: LiveCode, OpenXTalk
platforms: all
---

# prepare image

Gets a picture ready before it is shown.

## Syntax

```syntax
prepare image <image>
prepare image file <path>
```

## Description

In OpenXTalk this decodes the picture early, so it shows at once. Here the page decodes pictures itself, so the command only checks that the image or the file is there, and scripts that use it run unchanged. An image that isn't there is an error; for a file that isn't, `the result` says "invalid URL:" and the path, as in OpenXTalk.

## Examples

```xtalk
create image "Logo"
prepare image "Logo"
put the result is empty
```

```output
true
```

## Related

[`import`](import.command.md)
