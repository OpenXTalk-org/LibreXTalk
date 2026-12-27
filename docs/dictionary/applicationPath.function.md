---
name: applicationPath
type: function
layer: engine, host
status: built
synonyms: appPath
rules: ENV-5
compat: OpenXION
platforms: all
---

# applicationPath

Finds a program or application by its name and gives its whole path.

## Syntax

```syntax
applicationPath(<name>)
the applicationPath of "<name>"
applicationPath()
```

## Description

It looks in the folders of [`$PATH`](dollar.keyword.md) first, as scripts left it, so for a command it answers as `which` does. Then come the system's folders for applications: `appPath("Safari")` is `/Applications/Safari.app`. The folders are [`the applicationPaths`](applicationPaths.property.md). The ending, such as `.app` or `.exe`, can be left out. A whole path gives itself, if a program is there.

If there is none, it is empty, and so it is for an empty name. With nothing in the parentheses it is the program that runs the script: the application, or `xt`.

The form with `the` needs the name in quotes, as `the appPath of tStack` may be a custom property. It needs the permission files need (user level 6). In a web page it is always empty.

OpenXION also calls it `programPath` and `progPath`, and has others that find documents; those aren't here.

## Examples

```xtalk norun
if appPath("fluidsynth") is empty then
  answer "Please install FluidSynth first."
end if
launch appPath("TextEdit")
```

## Related

[`applicationPaths`](applicationPaths.property.md), [`$`](dollar.keyword.md), [`launch`](launch.command.md), [`commandName`](commandName.function.md)
