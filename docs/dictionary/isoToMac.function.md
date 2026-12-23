---
name: isoToMac
type: function
layer: engine
status: built
synonyms:
rules: UNI-7
compat: LiveCode
platforms: all
---

# isoToMac

Text as the MacRoman bytes a classic Mac would store, one character 0 to 255 for each.

## Syntax

```syntax
isoToMac(<text>)
the isoToMac of <text>
```

## Description

Each character becomes the character numbered as its MacRoman byte: ä (228) becomes 138, é 142, € 219. A character MacRoman doesn't have becomes `?`. The result is binary data in text's clothing, ready for `put ... into url "binfile:"` or a custom property a Mac stack reads; `isoToMac(macToISO(x))` gives back `x` for every byte.

## Examples

```xtalk
put charToNum(isoToMac("ä"))
put isoToMac("✓")
```

```output
138
?
```

## Related

[`isoToMac`](isoToMac.function.md), [`macToISO`](macToISO.function.md), [`textDecode`](textDecode.function.md), [`textEncode`](textEncode.function.md)
