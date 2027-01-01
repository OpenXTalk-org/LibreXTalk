---
name: recursionLimit
type: property
layer: engine
status: built
synonyms:
rules: HND-33
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# recursionLimit

How deeply handlers may call each other.

## Syntax

```syntax
the recursionLimit
set the recursionLimit to <number>
```

## Description

400000 at first. A handler that calls itself forever is stopped with an error when it reaches this. OpenXTalk counts it in bytes of memory; here each handler that waits for another counts as 400, so at first 1,000 may. Set it lower to find a runaway handler sooner, or higher for deep recursion: from 50 handlers to 10,000, whatever the number.

## Examples

```xtalk
function sumTo n
  if n is 0 then return 0
  return n + sumTo(n - 1)
end sumTo
set the recursionLimit to 2000000
put sumTo(3000)
```

```output
4501500
```

## Related

[`function`](function.control.md)
