---
name: part
type: control
layer: core syntax, object model
status: partial
synonyms: end part, property, contains, messages
rules: PRT-1 to PRT-6, PRT-14, VAR-5, PRT-16, PRT-22
compat: new in libreXTalk (like LiveCode behaviors and widgets)
platforms: all
---

# part ... end part

Defines a new kind of object, written in xTalk: its properties, the parts each new one starts with, and its handlers.

## Syntax

```syntax
part <Name> [plural <Plural>] [kind "<identifier>"] [extends <kind>]
  property <name> [default <value>] [type <type>] [choices <values>]
  messages <message>[, <message> ...]
  contains
    <kind> ["<name>"] [at <x>,<y>] [size <width>,<height>] [with <property> <value>, ...]
  end contains
  local <name> [= <value>]
  constant <name> = <value>
  <handlers>
end part
```

## Description

`messages` lists the messages the engine and the page send to the kind's instances, besides those of the kind it extends (PRT-16); a long list may take several `messages` lines. Every control and the card receive the generic part's messages (the mouse, keys, dragging, focus), and each standard kind adds its own: a field `returnInField` and `openField`, a button `menuPick`. `the xtMessages of <object>` lists them all.

`kind "org.example.piano"` registers the kind by an identifier, in reverse-domain form (PRT-14): `create widget "p" as "org.example.piano"` makes one, a widget saved with that kind in a stack from OpenXTalk or LiveCode opens as one, and it is the instance's `widgetKind`. It is the same as a first property `property widgetKind default "org.example.piano"`; a `property widgetKind` line wins over it. The standard library's `svgIcon` is registered as `com.livecode.widget.svgpath`.

A definition sits at the top of a script, beside its handlers: in a stack's script, or in a script `xt` or the page loads. Afterwards `create Counter "c1"` makes one, and `Counter "c1"`, `Counter 1`, `first Counter`, and `the number of Counters` find and count them, like the built-in kinds. The plural is the name plus `s` (`es`, `ies` where English wants them) unless `plural` gives one.

**What it extends (PRT-1):** a control kind (`group`, `button`, `field`, `scrollbar`, `image`, `graphic`, or a plain `part`, the default), or another part definition. An instance *is* an object of that built-in kind: it draws, holds parts, and is saved like one, marked with its kind (`<xt-group xt-part="Counter">` in a stack file), so a program without the definition still keeps all of it. `the name` gives `Counter "c1"`.

**Properties (PRT-3):** `property` declares one, with a default (quoted text, a number, or a word) and a type: `text` (the default), `number`, `integer`, `boolean`, `color`, `rect`, `point`, `array`, or `data`. A value of the wrong type is an error when set. Declared properties are custom properties with defaults, so `getProp` and `setProp` handlers see them. `choices "left,center,right"` lists the values an IDE offers in a menu, as the fourth item of [`xtPropertyInfo`](xtPropertyInfo.property.md) (PRT-22); other values can still be set.

**Parts it contains (PRT-4):** each new instance gets these as children, placed relative to its top left. Only a part that extends `group` can contain parts.

**Messages (PRT-5):** an instance's own script comes first, then its definition's handlers, then the definitions it extends, then its owners (card, background, stack), as with LiveCode's behaviors. `me` is the instance, and `pass` goes on along that path.

**Locals and constants (VAR-5):** `local` and `constant` outside the handlers are for this definition's handlers only. Each instance has its own values of the locals; they are not saved with it.

The standard kinds are defined the same way, in the standard library's `parts.xt` (`part button` with its properties); only the library may define a built-in kind. Part files are loaded with [`start using`](start-using.command.md).

**Not yet:** definitions seen only by their own stack, and presentation roles. A kind that isn't defined yet when a script is read can still be used where an object must come (`the count of Counter "c1"`, `send "x" to Counter 1`, `create Counter`); `put Counter 1` and `the number of Counters` need the definition loaded first.

## Examples

```xtalk
part Counter extends group
  property count default 0 type integer
  contains
    field "display" at 0,0 size 60,24
  end contains
  on bump
    set the count of me to the count of me + 1
    put the count of me into field "display" of me
  end bump
end part
create Counter "c1"
send "bump" to Counter "c1"
send "bump" to Counter "c1"
put the name of Counter 1 && the count of Counter 1
put field "display" of Counter 1
```

```output
Counter "c1" 2
2
```

## Related

[`getProp`](getProp.control.md), [`setProp`](setProp.control.md), [`create`](create.command.md)
