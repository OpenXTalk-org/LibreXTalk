---
name: menuMode
type: property
layer: object model
status: built
synonyms:
rules: MNU-1, MNU-2, MNU-21, MNU-36, MNU-41, MNU-42, MNU-43, MNU-45, MNU-46, MNU-48, MNU-49
compat: LiveCode
platforms: all
---

# menuMode

How a menu button shows its menu: pulldown, popup, option, comboBox, tabbed, or cascade. Applies to: buttons.

In a web page a pulldown or comboBox menu opens below the button; a popup opens where it was clicked; a cascade shows ▸ and opens to its right; tabbed shows its items as tabs.

An `option` menu is for a setting: the button, a rounded rectangle, shows the item chosen last, with small arrows up and down, and its menu opens over the button with that item (the [`menuHistory`](menuHistory.property.md)) under the pointer (MNU-45).

A `comboBox` is a text field with an arrow button at its end (MNU-43). What is typed or chosen is the button's [`label`](label.property.md). What typing does is its [`autoComplete`](autoComplete.property.md): at first it shows the items that contain the text; the arrow, or the Down arrow key, shows them all. The best match is highlighted, one that starts with the text first, and Return chooses it (MNU-46). To keep other text, press Escape before Return, or just leave the field. Choosing an item sends `menuPick`. The button also gets a field's messages, such as `openField` and `closeField`, as in OpenXTalk.

## Syntax

```syntax
the menuMode of <object>
set the menuMode of <object> to <value>
```

A `pulldown` button is a rounded button with a small triangle pointing down at its end. Set its [`showBorder`](showBorder.property.md) to false, or its [`borderWidth`](borderWidth.property.md) to 0, to make it flat with no triangle, like a desktop menubar's title, so a row of them looks like a menubar (MNU-21, MNU-49).

A menu button's text lists its items, one per line, with marks (MNU-1, MNU-36): a line that is just `-` is a separator; a leading `(` greys the item out; `!c` checks it and `!n` leaves a check item unchecked; `!r` puts a diamond before it (a chosen radio item) and `!u` leaves a radio item without one; each leading tab makes the line a submenu item of the line above. The `(` and `!` marks may go before the tabs, as OXT writes them. `/X` at the end makes X the item's Command-key (Control-key) shortcut, and other keys may be held with it, written before the key as marks, `^` Command, `@` Shift, `#` Option (Alt), `%` Control, or as words with a space before the key: `Redo/^@Z` and `Redo/command shift Z` are both Shift-Command-Z (MNU-41); off a Mac, Command and Control are both the Control key. The key may also be one of OXT's named keys (MNU-42): `F1` to `F15`, `Left`, `Up`, `Right`, `Down`, `Backspace`, `Delete`, `Tab`, `Space`, `Return`, `Enter` (the keypad's), `Home`, `End`, `Escape`, `PgUp`, `PgDown`, and `Insert`; a named key alone (`Help/F1`) is pressed with no other key, and with marks or words it has those (`Back/^Left`); while text is typed, only an F key alone is a menu's, so Tab, Return, and the arrows stay the field's. A menu item's `commandChar` is its key, a character or a named key; setting it keeps the keys held with it; `&` before a letter makes it the item's keyboard letter and isn't shown. `&&`, `//`, and `\(` are a plain `&`, `/`, and `(`.

## Examples

```xtalk
create button "M"
put the menuMode of button "M"
```

```output
pulldown
```

```xtalk
create button "Window"
set the text of button "Window" to "!rMessage Box" & return & "!uTools" & return & "Font" & return & "!u" & tab & "none"
put the checkMark of menuItem 1 of button "Window" && the checkMark of menuItem 2 of button "Window"
```

```output
true false
```
