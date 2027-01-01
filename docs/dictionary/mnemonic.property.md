---
name: mnemonic
type: property
layer: object model, backend
status: built
synonyms:
rules: BTN-24
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# mnemonic

Which letter of a button's label clicks it with the Alt key.

## Syntax

```syntax
the mnemonic of <button>
set the mnemonic of <button> to <number>
```

## Description

The number of a character of the label, from 1, or 0 (at first) for none. On Windows and Linux that letter is underlined, and Alt with it clicks the button, even while typing in a field. On a Mac it does nothing, as there Option types characters. For a key that works everywhere, use [`accelKey`](accelKey.property.md).

## Examples

```xtalk
create button "Save"
set the mnemonic of button "Save" to 1
put the mnemonic of button "Save"
```

```output
1
```

## Related

[`accelKey`](accelKey.property.md), [`label`](label.property.md)
