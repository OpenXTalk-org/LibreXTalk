---
name: OnCreate
type: message
layer: object model
status: built
synonyms:
rules: WID-2
compat: LiveCode Builder (a widget's OnCreate)
platforms: all
---

# OnCreate

Sent to a new instance of a part definition, so it can set itself up.

## Syntax

```syntax
on OnCreate
```

## Description

`create <kind>` sends OnCreate to the new instance, and to each instance its definition made inside it, after `it` holds the new one. Only the instance's part definitions get it, as only a widget gets LiveCode Builder's `OnCreate`: the instance's own script, its card, and its stack don't.

A handler that ends doesn't change `the result`.

## Examples

```xtalk
part Dial extends graphic
  on OnCreate
    set the lineSize of me to 4
  end OnCreate
end part
create Dial "Volume"
put the lineSize of graphic "Volume"
```

```output
4
```

## Related

[`OnLoad`](OnLoad.message.md), [`svgIcon`](svgIcon.object.md)
