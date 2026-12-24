---
name: as
type: operator
layer: engine
status: built
synonyms:
rules: TYP-4, ARR-15, ARR-17, ARR-19
compat: LiveCode
platforms: all
---

# as

Converts a value to a kind, or stops with an error if it can't be one.

## Syntax

```syntax
<value> as a | an integer | number | boolean | string | name | binary string | array | sequence | list | dictionary | property list
```

## Description

Converts the value just before it, as a function takes its parameter: `1 + 2 as a string` converts only the 2. Use parentheses to convert more: `(1 + 2) as a string`. Conversions can follow one another: `5 as an integer as a string`. As in OpenXTalk 9.7.1 (checked 2026-12-11):

- **as an integer:** a whole number from -2147483647 to 2147483647 (`"7"`, `5.0`, `"1e2"`); anything else is an error.
- **as a number:** any number, including hexadecimal; empty is 0; other text is an error. The result is strictly a real.
- **as a boolean:** `true` or `false`, ignoring case; anything else is an error.
- **as a string, as a name:** the value as text, strictly a string. An array with elements is an error.
- **as a binary string:** the text as bytes, one per character.
- **as an array:** the array without its mark of a sequence or a dictionary; empty becomes an empty array; anything else is an error.
- **as a sequence** (or **as a list**, ARR-17): the array marked as a sequence (ARR-15); its keys must be 1 to N; empty becomes an empty sequence.
- **as a dictionary** (or **as a property list**, SenseTalk's name, ARR-19): the array marked as a dictionary, even with keys 1 to N, so it is written to JSON as an object; empty becomes an empty dictionary.

`as` keeps its other meanings where no kind follows it: `go stack "Tools" as palette`, `save this stack as tPath`, `do tScript as appleScript`.

## Examples

```xtalk
put "7" as an integer + 1
put ("7" as an integer) is strictly an integer
put "TRUE" as a boolean
try
  put 5.5 as an integer
catch tError
  put "not an integer"
end try
```

```output
8
true
true
not an integer
```

## Related

[`is strictly`](is-strictly.operator.md), [`is a`](is-a.operator.md)
