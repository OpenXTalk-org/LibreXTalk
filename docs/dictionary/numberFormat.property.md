---
name: numberFormat
type: property
layer: engine
status: built
synonyms:
rules: NUM-1
compat: HyperCard, LiveCode
platforms: all
---

# numberFormat

How computed numbers become text, for the rest of the current handler.

## Syntax

```syntax
the numberFormat
set the numberFormat to <pattern>
```

## Description

In the pattern, the zeros before the point are the fewest whole digits, the zeros after it the fewest decimals, and the zeros and `#` signs after it the most: `0.00` shows 2 as `2.00` and 1/3 as `0.33`; `#.##` shows 1/2 as `.5`; `000` shows 7 as `007`. Only computed numbers are shaped; numbers typed into a script, and text, are left as written. Each handler starts with the default, `0.##########` (up to ten decimals), and its own setting ends with it; `set the numberFormat to default` goes back to it sooner; code run by `do` shares its handler's. HyperCard's and LiveCode's default is `0.######`: values here are text, as in HyperCard, so a longer default keeps chained arithmetic precise.

## Examples

```xtalk
set the numberFormat to "0.00"
put 1 / 3
put 1 + 1
put 3.14159
```

```output
0.33
2.00
3.14159
```

## Related

[`round`](round.function.md)
