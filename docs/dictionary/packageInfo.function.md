---
name: packageInfo
type: function
layer: standard library
status: built
synonyms:
rules: PKG-11, PKG-17
compat: libreXTalk
platforms: all
---

# packageInfo

A loaded package's record, as an array.

## Syntax

```syntax
packageInfo(<id>)
```

## Description

The keys, each there when the package gives it: `id`, `title`, `version`, `kind` (`library`, `widget`, ...), `author`, `license`, `requires` (ids, one a line), `format` (`script`, `data`, `package folder`, or `extension folder`), `file`, `folder`, `resources`, `description`, `handlers`, `icon`, `svgIcon`, `guide`, `module`, `widget` (how a widget is drawn), and `notes` (what the engine can't do with it).

`properties` holds a widget's properties by name, each with what the manifest says of it: `get` and `set` (their kinds), and the Inspector's `editor`, `label`, `section`, `default`, `min`, `max`, and `step`.

`docs` holds an extension's `api.lcdoc`: `docs["library"]` the package's own keys, and `docs["entries"][1]`, `[2]`, ... an entry each, with lowercase keys (`name`, `type`, `syntax`, `summary`, `description`, `example`, ...).

Empty when no package of that id is loaded.

## Examples

```xtalk
load extension from data ("script" && quote & "com.example.two" & quote & return & "function two" & return & "return 2" & return & "end two")
put packageInfo("com.example.two") into tInfo
put tInfo["format"]
unload extension "com.example.two"
put packageInfo("com.example.two") is empty
```

```output
data
true
```

## Related

[`load extension`](load-extension.command.md), [`loadedExtensions`](loadedExtensions.function.md)
