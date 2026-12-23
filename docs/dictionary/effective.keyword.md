---
name: effective
type: keyword
layer: object model, host
status: built
synonyms:
rules: THM-1, THM-2, THM-3, THM-4, WIN-16, PKG-5
compat: LiveCode
platforms: all
---

# effective

`the effective` color of an object: its own if set, else inherited; and `the effective stackAppearance`: light or dark.

## Syntax

```syntax
the effective <color property> of <object>
the effective stackAppearance of <object>
the effective rect of <object>
the effective filename of <object>
```

## Description

Colors inherit along the object, its groups, its card, the card's background, then the stack. A part on a background goes from the background to the stack. When nothing along the way sets the color, it comes from the theme: the color of the role this property plays for this kind (a button's `backColor` is the control face, a field's the field surface, a card's the window surface), in light or dark by `the effective stackAppearance`. The theme's colors are the system's own where the host gives them (macOS's in `xt`; the selection and accent colors in a browser) and the engine's built-in light and dark colors elsewhere.

`the effective filename` is the file of the object's stack, or of its main stack when the stack has none (PKG-5, as in OpenXTalk): a library finds its own folder this way.

`the effective rect` of a stack includes its window's title bar and edges, once the window has been drawn. For any other object it is the `rect`.

## Examples

```xtalk
create button "B"
set the backColor of this card to "navy"
put the effective backColor of button "B"
put the effective stackAppearance of button "B"
```

```output
navy
light
```

```xtalk
create field "F"
put the effective backColor of field "F"
set the stackAppearance of this stack to "dark"
put the effective backColor of field "F"
```

```output
#FFFFFF
#2A2A2D
```

## Related

[`backColor`](backColor.property.md), [`stackAppearance`](stackAppearance.property.md)
