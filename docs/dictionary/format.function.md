---
name: format
type: function
layer: engine
status: built
synonyms:
rules: FMT-1
compat: LiveCode
platforms: all
---

# format

Text with values put into it, laid out by the rules of C's `printf`.

## Syntax

```syntax
format(<text> [, <value>, ...])
```

## Description

Each `%` and a letter stands for the next value: `%s` text, `%d` a whole number, `%f` a decimal number, `%e` and `%g` scientific notation, `%x` and `%o` hexadecimal and octal, `%c` a character by its number. A number before the letter is the least width, with `0` for zeros and `-` to fill on the right, and `.2` gives the places after the decimal point. `%%` is a percent sign.

`\n`, `\t`, and C's other escapes work in the text, and here only, `\"` is a quotation mark.

## Examples

```xtalk
put format("%s: %05.1f", "Total", 3.14159)
put format("say \"%s\"", "hi")
```

```output
Total: 003.1
say "hi"
```

## Related

[`numberFormat`](numberFormat.property.md)
