---
name: customKeys
type: property
layer: object model
status: built
synonyms: userProperties
rules: PRP-14, PRP-16
compat: LiveCode
platforms: all
---

# customKeys

The names of the custom properties a script gave an object, one a line, in name order.

## Syntax

```syntax
the customKeys of <object>
set the customKeys of <object> to <lines>
```

## Description

A custom property is one a script made up, by setting a property the object doesn't have, such as `the uScore`. The customKeys lists only those: not the object's built-in properties, not OpenXTalk's standard properties that libreXTalk hasn't built yet, and not those a part's definition declares.

Setting the customKeys keeps the custom properties listed, with their values, adds the new ones listed, empty, and deletes the ones not listed; setting it to empty deletes them all. A built-in property's name is an error.

Names come back in lowercase: libreXTalk keeps property names in lowercase, and a property's name matches whatever case a script writes it in.

While a [`customPropertySet`](customPropertySet.property.md) is chosen they are that set's; `the customKeys["uSet"]` is a set's at any time.

## Examples

```xtalk
create button "B"
set the uScore of button 1 to 5
set the uName of button 1 to "Ann"
put the customKeys of button 1
set the customKeys of button 1 to "uScore"
put the customKeys of button 1
put the uScore of button 1
```

```output
uname
uscore
uscore
5
```

## Related

[`customProperties`](customProperties.property.md), [`properties`](properties.property.md)
