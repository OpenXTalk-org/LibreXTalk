---
name: OnLoad
type: message
layer: object model
status: built
synonyms:
rules: WID-3
compat: LiveCode Builder (a widget's OnLoad)
platforms: all
---

# OnLoad

Sent to a part definition's instance made from a LiveCode widget when its stack opens, with what the widget saved.

## Syntax

```syntax
on OnLoad pState
```

## Description

A part definition stands in for a kind of LiveCode widget when its `widgetKind` property's default is that kind's name, such as `com.livecode.widget.svgpath`. When a stack from LiveCode or OpenXTalk opens, each widget of that kind becomes an instance of the definition, and its definition gets OnLoad with the array the widget saved (its `OnSave` in LiveCode Builder), in the widget's own names.

As with [`OnCreate`](OnCreate.message.md), only the instance's definitions get it, and `the result` after opening the stack stays what opening it said.

## Examples

```xtalk
part Gauge extends graphic
  property widgetKind default "org.example.gauge"
  on OnLoad pState
    set the lineSize of me to pState["thickness"]
  end OnLoad
end part
create Gauge "Speed"
put the widgetKind of graphic "Speed"
```

```output
org.example.gauge
```

## Related

[`OnCreate`](OnCreate.message.md), [`OnSave`](OnSave.message.md), [`svgIcon`](svgIcon.object.md)
