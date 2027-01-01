---
name: icon
type: property
layer: object model
status: built
synonyms:
rules: ICN-1, ICN-2, BTN-25, PIC-1, PIC-2, MHC-16
compat: HyperCard, LiveCode
platforms: all
---

# icon

The image a button shows, given by the image's id or its name; 0 shows none. Applies to: buttons.

The image is looked up by id in the button's own stack first, then in its mainstack, that one's substacks, and the other open stacks (ICN-3), so a library stack can hold a set of icons. Dropping a picture from the [Image Library](xtShowPalette.command.md) on a button keeps a copy in a substack named "Resources" (IDE-30). Ids 301 to 608 and 801 to 999 come with libreXTalk, for when no stack has an image with that id: the 507 icons of the MetaCard IDE, with logos and flags as they were in the 1990s (their license is in the pack). An icon given by a name is kept as that image's id, and as 0 if there is no such image (BTN-25). Setting any of a button's icons sets its `showIcon` to true, and taking the last one away sets it to false. The icon is drawn above the button's label. They are in a pack beside the engine, and a standalone carries only those its stack uses (PIC-1, PIC-2); a script that works an icon's number out makes it carry all of them. An id that names no image shows nothing; imported stacks keep such ids (often LiveCode's own icon set, which isn't part of the stack) and list them in `the result` when opened.

A stack imported from HyperCard brings its own icons (its `ICON` resources, and its `cicn` and `ICN#` ones) as images in a substack named "Icons", each with its resource's number as its id and its name, so its buttons find them (MHC-16). HyperCard's own icons and the Home stack's are Apple's and aren't imported: `the result` lists the numbers its buttons use that it doesn't hold.

## Syntax

```syntax
the icon of <button>
set the icon of <button> to <image id or name>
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
