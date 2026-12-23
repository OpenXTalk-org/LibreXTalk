---
name: effective
type: keyword
layer: object model, host
status: built
synonyms:
rules: THM-1, THM-2, THM-3, THM-4, WIN-16, PKG-5, EFF-1, EFF-2, EFF-3, EFF-4, EFF-5, EFF-6, EFF-7, THM-7
compat: LiveCode
platforms: all
---

# effective

The value of a property an object actually uses: its own if set, else inherited from its groups, card, background, or stack. Any property takes it.

## Syntax

```syntax
the effective <property> of <object>
the effective <text style> of <chunk> of <field>
the effective filename of <object>
```

## Description

Colors inherit along the object, its groups, its card, the card's background, then the stack. A part on a background goes from the background to the stack. When nothing along the way sets the color, it comes from the theme: the color of the role this property plays for this kind (a button's `backColor` is the control face, a field's the field surface, a card's the window surface), in light or dark by `the effective stackAppearance`. A theme color reads as `r,g,b` (each 0 to 255, no alpha), as OpenXTalk gives scripts, so `item 1 of the effective hiliteColor` is its red (THM-7); a color that was set keeps the form it was set in, `navy` or `#FF0000` or `10,20,30`. The theme's colors are the system's own where the host gives them (macOS's in `xt`; the selection and accent colors in a browser) and the engine's built-in light and dark colors elsewhere.

`the effective filename` is the file of the object's stack, or of its main stack when the stack has none (PKG-5, as in OpenXTalk): a library finds its own folder this way.

`the effective textFont` and `the effective textSize` inherit the same way, from the object's own up to the stack; with nothing set the font is empty and the size 12. As in OpenXTalk, a new object has no textFont or textSize of its own (EFF-7), so a button in an 18-point stack is 18 points, and the page draws it that way. `the effective textStyle` doesn't inherit, as in OpenXTalk: it is the object's own, or `plain`. `the effective textHeight` is the textHeight if one was set, else 4/3 of the effective textSize, rounded down.

`the effective visible` is false when the object or any group it is in is hidden. Any other property's effective value is its plain value, so a script can ask for the effective value of anything.

For a chunk of a field, the effective textSize, textColor, backColor, and textStyle are the chunk's own where it sets one (a color as `r,g,b`, as OpenXTalk gives it), else the field's effective value; `mixed` when the chunk's runs differ. As in OpenXTalk, the effective textFont of a chunk is the field's, even where the chunk sets its own.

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
255,255,255
42,42,45
```

```xtalk
set the textFont of this stack to "Courier"
create group "G"
create graphic "Line" in group "G"
set the textStyle of group "G" to "bold"
put the effective textFont of graphic "Line" && the effective textSize of graphic "Line"
put the effective textStyle of graphic "Line" && the effective textHeight of graphic "Line"
hide group "G"
put the effective visible of graphic "Line"
```

```output
Courier 12
plain 16
false
```

## Related

[`backColor`](backColor.property.md), [`stackAppearance`](stackAppearance.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md), [`visible`](visible.property.md)
