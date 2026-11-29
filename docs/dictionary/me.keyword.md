---
name: me
type: keyword
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# me

The object whose script is running.

## Syntax

```syntax
me
```

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseUp; put the short name of me; end mouseUp"
send mouseUp to button "B"
```

```output
B
```

## Related

[`target`](target.keyword.md)
