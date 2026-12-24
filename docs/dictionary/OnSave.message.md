---
name: OnSave
type: message
layer: object model
status: built
synonyms:
rules: OXT-22, WID-4
compat: LiveCode Builder (a widget's OnSave)
platforms: all
---

# OnSave

Sent to a part definition's instance standing in for a LiveCode widget when its stack is saved in OpenXTalk's format; what the handler returns is what the widget saves.

## Syntax

```syntax
on OnSave
```

## Description

A part definition stands in for a kind of LiveCode widget when its `widgetKind` property's default is that kind's name. When a stack is saved as a `.livecode`, `.oxtstack`, or `.rev` file, each instance becomes the widget, and its definition gets OnSave first: the array the handler returns, in the widget's own names, is saved as the widget's state, which [`OnLoad`](OnLoad.message.md) gets back when the stack opens again, in libreXTalk, OpenXTalk, or LiveCode.

An instance whose definition has no OnSave is saved with its kind alone, and the host gets a warning. As with OnLoad, only the instance's definitions get it.

## Examples

```xtalk
part Gauge extends graphic
  property widgetKind default "org.example.gauge"
  on OnSave
    put the lineSize of me into tState["thickness"]
    return tState
  end OnSave
end part
create Gauge "Speed"
put the widgetKind of graphic "Speed"
```

```output
org.example.gauge
```

## Related

[`OnLoad`](OnLoad.message.md), [`save`](save.command.md)

In a stack saved for OpenXTalk, each value keeps the type the widget's own `OnLoad` takes (OXT-22): text is saved as text, even `4`, and a number made by arithmetic (`put the borderWidth of me + 0 into tState["borderWidth"]`) as a number.
