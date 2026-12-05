---
name: the
type: keyword
layer: core syntax
status: built
synonyms:
rules: EXP-7, EXP-10, EXP-12, LEX-13
compat: HyperCard, LiveCode
platforms: all
---

# the

Comes before a property, a function without parentheses, or a count: `the name of button 1`, `the date`, `the number of cards`.

## Syntax

```syntax
the <property> of <object>
the <function> [of <value>]
<property> of <object>
```

## Description

Real scripts often leave `the` out, so libreXTalk reads a property without it when it can tell. A property every part has, or a built-in function, may always go without it: `loc of me`, `number of words of x` (EXP-7). Any other property may go without it when an object follows `of`: `thumbPos of me`, `imageData of image "a"` (EXP-10). A word that is the index of a chunk or object (`line i of field 1`, `button i of card 2`) and `it` are never read this way.

A function read with `the` can also be called with parentheses and nothing in them, as in LiveCode: `mouseH()` is `the mouseH`, and `selectedObject()` is `the selectedObject` (EXP-12). Properties, such as `the lockScreen`, have no such form. A handler of the same name doesn't change this: the built-in is used.

Names of variables and handlers may hold letters, digits, and underscores, and also other symbols, as in old Mac scripts: `∆x`, and a `?` inside or at the end, as in `tDone?` and `isImage?()` (LEX-13).

## Examples

```xtalk
create button "B"
set the thumbPos of button "B" to 12
put thumbPos of button "B"
put 3 into ∆x
put ∆x
put mouseH() is the mouseH
```

```output
12
3
true
```

## Related

[`number`](number.keyword.md), [`effective`](effective.keyword.md)
