---
name: disabledIcon
type: property
layer: object model
status: built
synonyms:
rules: ICN-1
compat: LiveCode
platforms: all
---

# disabledIcon

The image a button shows instead of its icon while it is disabled, by the image's id; 0 keeps the icon. Applies to: buttons.

The image is looked up by id in the button's own stack first, then in the other open stacks, so a library stack can hold a set of icons. The icon is drawn above the button's label. An id that names no image shows nothing; imported stacks keep such ids (often LiveCode's own icon set, which isn't part of the stack) and list them in `the result` when opened.

## Syntax

```syntax
the disabledIcon of <button>
set the disabledIcon of <button> to <image id>
```

## Examples

```xtalk
create image "Star"
create button "Fave"
set the disabledIcon of button "Fave" to the short id of image "Star"
put the disabledIcon of button "Fave" is the short id of image "Star"
```

```output
true
```

## Related

[`icon`](icon.property.md), [`armedIcon`](armedIcon.property.md), [`hiliteIcon`](hiliteIcon.property.md), [`disabledIcon`](disabledIcon.property.md), [`visitedIcon`](visitedIcon.property.md), [`image`](image.object.md)
