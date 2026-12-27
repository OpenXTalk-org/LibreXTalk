---
name: windowShape
type: property
layer: object model, backend
status: partial
synonyms:
rules: WIN-55
compat: LiveCode, OpenXTalk
platforms: all
---

# windowShape

The id of an image whose opaque part is the shape of a stack's window. Applies to: stacks (0 at first, for the usual shape).

## Syntax

```syntax
set the windowShape of <stack> to <image id>
set the windowShape of <stack> to 0
```

## Description

What is under the image's see-through part isn't drawn, and what is half see-through shows half. The image is one of the stack's, or else of another open stack; it may be hidden. The window has no title bar or edges, so give people a way to move and close it.

Not yet: clicks in the parts cut out still go to the stack, and a stack in a system window of its own in the Mac app keeps its title bar, with the cut-out parts plain.

## Examples

```xtalk
create image "Shape"
set the windowShape of this stack to the id of image "Shape"
put the windowShape of this stack is the id of image "Shape"
```

```output
true
```

## Related

[`decorations`](decorations.property.md), [`blendLevel`](blendLevel.property.md)
