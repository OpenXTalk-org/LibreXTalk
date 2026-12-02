---
name: urlEncode
type: function
layer: engine
status: built
synonyms:
rules: URL-6
compat: LiveCode
platforms: all
---

# urlEncode

Text made safe for a web address or form data.

## Syntax

```syntax
urlEncode(<text>)
```

## Description

Letters, digits, and `-`, `.`, `_`, `*` stay as they are; a space becomes `+`; every other byte becomes `%` and two hexadecimal digits, as an HTML form sends text. It works on bytes: text whose characters are all 0 to 255 goes one byte a character, other text as UTF-8 (BIN-3), so for UTF-8 use `urlEncode(textEncode(t, "UTF-8"))`. [`urlDecode`](urlDecode.function.md) undoes it. The set of characters left alone is as remembered from LiveCode (Provisional).

## Examples

```xtalk
put urlEncode("fish & chips")
```

```output
fish+%26+chips
```

## Related

[`urlDecode`](urlDecode.function.md), [`files`](files.function.md), [`base64Encode`](base64Encode.function.md)
