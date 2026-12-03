---
name: markdownText
type: property
layer: object model
status: built
synonyms:
rules: STY-7
compat: libreXTalk
platforms: all
---

# markdownText

A field's text with its styles as GitHub-flavored Markdown. A field has lines and character styles, so:

- a heading is a bold line in a larger size;
- a list item starts with a bullet (`•`), a task with a box (`☐` or `☑`);
- code is in the `monospace` font;
- a link has a `linkText`; a picture is its description, linked to the picture;
- a table's cells are separated by tabs.

Writing turns these back, except tables. Markdown can't say colors, fonts, or sizes, so they are left out. Applies to: fields, chunks of their text.

## Syntax

```syntax
the markdownText of <field>
set the markdownText of <field> to <text>
the markdownText of <chunk> of <field>
set the markdownText of <chunk> of <field> to <text>
```

## Examples

```xtalk
create field "F"
set the markdownText of field "F" to "# Shopping" & return & "- **fresh** bread"
put field "F"
put the markdownText of field "F"
```

```output
Shopping
• fresh bread
# Shopping
- **fresh** bread
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md)
