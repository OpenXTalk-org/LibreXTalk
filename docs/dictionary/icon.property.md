---
name: icon
type: property
layer: object model
status: built
synonyms:
rules: ICN-1, ICN-2
compat: LiveCode
platforms: all
---

# icon

The image a button shows, given by the image's id; 0 shows none. Applies to: buttons.

The image is looked up by id in the button's own stack first, then in the other open stacks, so a library stack can hold a set of icons. Ids 301 to 334 are built in, for when no stack has an image with that id: the tool, arrow, and alert icons of the MetaCard IDE (their license is in `crates/xt-core/src/icons/LICENSE.txt`). The icon is drawn above the button's label. An id that names no image shows nothing; imported stacks keep such ids (often LiveCode's own icon set, which isn't part of the stack) and list them in `the result` when opened.

## Syntax

```syntax
the icon of <button>
set the icon of <button> to <image id>
```

## Examples

```xtalk
create image "Star"
create button "Fave"
set the icon of button "Fave" to the short id of image "Star"
put the icon of button "Fave" is the short id of image "Star"
```

```output
true
```

## Related

[`icon`](icon.property.md), [`armedIcon`](armedIcon.property.md), [`hiliteIcon`](hiliteIcon.property.md), [`disabledIcon`](disabledIcon.property.md), [`visitedIcon`](visitedIcon.property.md), [`image`](image.object.md)
