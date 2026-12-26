---
name: searchField
type: object
layer: standard library, backend
status: built
synonyms: searchFields
rules: SCH-1, SCH-2, SCH-3, OXT-33, OXT-34
compat: libreXTalk
platforms: all
---

# searchField

A field to search with: an icon, the text typed, and a button that clears it. A standard kind defined in the standard library with `part searchField extends button`.

## Syntax

```syntax
create searchField [<name>]
the iconPath of <searchField>
set the iconPath of <searchField> to <path data>
```

## Description

A searchField is a button whose [`menuMode`](menuMode.property.md) is `comboBox`, so `button "Name"` names it too, and it works as a combo box does. The button's `text` is the list it finds things in, one item a line. Its [`label`](label.property.md) is what was typed or chosen. What typing does is its [`autoComplete`](autoComplete.property.md): at first it lists the items that contain the text and highlights the best match, which Return chooses. The Down arrow key shows the whole list. With no `text` there is no list, and a script can do the searching.

- `iconPath`: the icon, as SVG path data, drawn in the text color. It is a magnifier at first; empty shows none. An icon of a loaded [family](iconFamilies.function.md) works too: `set the iconPath of searchField "Find" to iconSVGPathFromName("OXTide/Star")`.
- The clear button shows while there is text.
- Its colors follow the stack's [`stackAppearance`](stackAppearance.property.md), light or dark, as a field's do.

Saved in OpenXTalk's format, a searchField is a group that looks and works much the same there: it filters its list, and its script gets `textChanged` and `menuPick`. There it is `group "Name"`, its list is `the xtItems` of the group, and typing always lists the items that contain the text. It is dark or light as the system is; set the group's `xtAppearance` to `dark` or `light` to choose, which shows when the card opens or the field gets the focus. Opened in libreXTalk again it is a searchField (OXT-34).

It gets `textChanged` as the text changes, by the clear button too, `menuPick` when an item is chosen, and `openField`, then `closeField` or `exitField`, as the person comes and goes.

## Examples

```xtalk
create searchField "Find"
set the text of searchField "Find" to "Apple" & return & "Banana"
put the menuMode of searchField "Find"
set the iconPath of searchField "Find" to "M0,0 L10,5 L0,10 Z"
put the iconPath of searchField "Find"
```

```output
comboBox
M0,0 L10,5 L0,10 Z
```

## Related

[`autoComplete`](autoComplete.property.md), [`menuMode`](menuMode.property.md), [`svgIcon`](svgIcon.object.md)
