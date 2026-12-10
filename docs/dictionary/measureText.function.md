---
name: measureText
type: function
layer: engine, backend
status: partial
synonyms:
rules: MSR-2
compat: LiveCode, OpenXTalk
platforms: all
---

# measureText

How much room some text needs in an object's font: its width, or its width and height.

## Syntax

```syntax
measureText(<text>, <object>)
measureText(<text>, <object>, "width")
measureText(<text>, <object>, "size")
```

## Description

The text is measured alone, in the font, size, and style the object draws its text in, with no margins or border: a palette uses it to size its buttons to their longest label. With `"size"` it gives `width,height`, all the lines' height.

The object is a reference: `measureText(tLabel, button "OK")` uses the button's font, not its contents.

In the page, what draws the text measures it. Elsewhere, with nothing that draws text, it is an estimate from the text size. The `"bounds"` mode isn't built yet and is an error.

## Examples

```xtalk
create button "Sample"
set the textSize of button "Sample" to 20
put measureText("Hello", button "Sample", "size")
```

```output
50,27
```

## Related

[`formattedWidth`](formattedWidth.property.md)
