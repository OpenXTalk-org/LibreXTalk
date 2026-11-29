---
name: image
type: object
layer: object model
status: built
synonyms: images
rules:
compat: HyperCard, LiveCode
platforms: all
---

# image

An image, shown from a file.

## Syntax

```syntax
image <number or name>
image id <id> [of stack <stack>]
<ordinal> image
image <n> of <object>
```

## Examples

```xtalk
create image "Logo"
put the number of images
```

```output
1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
