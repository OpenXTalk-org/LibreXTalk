---
name: params
type: function
layer: engine
status: built
synonyms:
rules: HND-22
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# params

The current handler's name and arguments as one text, in OpenXTalk's form (HND-22): the name, then each argument in quotes, separated by commas; after a space in a message handler (`demo "1","2"`), in parentheses in a function handler (`f("1","2")`). Arguments are evaluated before they are passed, so `demo 1+1` gives `demo "2"`. To get an argument's value, use `param(n)` rather than taking the quotes off an item.

## Syntax

```syntax
params()
the params
```

## Examples

```xtalk
on demo
  put the params
end demo
demo 1, 2
```

```output
demo "1","2"
```

## Related

[`param`](param.function.md)
