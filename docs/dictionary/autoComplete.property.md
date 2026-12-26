---
name: autoComplete
type: property
layer: object model, backend
status: built
synonyms: 
rules: MNU-46, MNU-47
compat: libreXTalk
platforms: all
---

# autoComplete

What typing in a combo box does. Applies to: menu buttons whose menuMode is comboBox (`filter,highlight` at first).

## Syntax

```syntax
set the autoComplete of <button> to <list>
get the autoComplete of <button>
```

## Description

The value is any of these words, with commas between them, in any order:

| word | what typing does |
|---|---|
| `filter` | opens the list with only the items that match |
| `highlight` | opens the list with the best match highlighted, and Return chooses it |
| `complete` | types the rest of the best match that starts with the text, selected, so the next key replaces it |
| `starts` | only items that start with the text match; without it, items that contain it anywhere do |

With `highlight` but not `filter` the whole list shows. Empty does none of it: the person types, and opens the list with the arrow. Combo boxes elsewhere work like these:

| like | autoComplete |
|---|---|
| a web search box | `filter,highlight` |
| GTK | `filter,starts` |
| Windows, suggesting and completing | `filter,starts,complete` |
| Qt, or macOS with completion on | `complete` |
| macOS | empty |

The button gets `textChanged` as the text changes, `menuPick` when an item is chosen, and `openField`, then `closeField` or `exitField`, as the person comes and goes.

## Examples

```xtalk
create button "City"
set the style of button "City" to "menu"
set the menuMode of button "City" to "comboBox"
put the autoComplete of button "City"
set the autoComplete of button "City" to "complete"
put the autoComplete of button "City"
```

```output
filter,highlight
complete
```

## Related

[`menuMode`](menuMode.property.md), [`menuLines`](menuLines.property.md)
