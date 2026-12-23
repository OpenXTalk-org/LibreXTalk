---
name: macToISO
type: function
layer: engine
status: built
synonyms:
rules: UNI-7
compat: HyperCard, LiveCode
platforms: all
---

# macToISO

Text made on a classic Mac, in the MacRoman character set, as the characters it means.

## Syntax

```syntax
macToISO(<text>)
the macToISO of <text>
```

## Description

Each character numbered 0 to 255 is taken as a MacRoman byte, the way binary data reads as text, and becomes the character that byte means: 138 becomes ä (228), 165 the bullet •, 240 Apple's logo (U+F8FF). Characters below 128 are the same in both sets and stay as they are; wider characters pass through. The name is OpenXTalk's: on a Mac there, the result is ISO-8859-1 (Windows Latin 1), and here it is Unicode text, which holds every MacRoman character. Use it on Mac text read as binary data, or numbers from `numToChar`; for a whole file, `textDecode(url ("binfile:" & tPath), "MacRoman")` does the same.

## Examples

```xtalk
put charToNum(macToISO(numToChar(138)))
put macToISO(numToChar(142)) & "l" & macToISO(numToChar(143)) & "ve"
```

```output
228
élève
```

## Related

[`isoToMac`](isoToMac.function.md), [`macToISO`](macToISO.function.md), [`textDecode`](textDecode.function.md), [`textEncode`](textEncode.function.md)
