---
name: load extension
type: command
layer: standard library
status: partial
synonyms: load package, unload extension, unload package
helpers: xtLoadPackage, xtUnloadPackage, xtZipEntries, xtZipEntry
rules: PKG-5, PKG-6, PKG-10, PKG-16, PKG-17, PKG-18, PKG-19, ZIP-4, ZIP-5, ZIP-6, ZIP-7
compat: OpenXTalk, LiveCode (load extension, unload extension); load package and unload package are libreXTalk's
platforms: all
---

# load extension

Loads a package while the engine runs, or unloads one: a script-only library, a package folder or its zipped `.xtpkg`, or an installed OpenXTalk or LiveCode extension folder or its `.lce`.

## Syntax

```syntax
load extension from file <path> [with resource path <folder>]
load extension from data <library text>
unload extension <id>
load package from file <path>
unload package <id>
```

## Description

`from file` takes one of these:

- **A script-only library**, a text file whose first line (after blank and comment lines) is `script "name"`, as OpenXTalk and LiveCode save one (`.livecodescript`). Its handlers go into the message path after the stack, as [`start using`](start-using.command.md) puts a library there. The package's id is the name in the header. `from data` takes the same text instead of a file.
- **A package folder** with a `package.md` at its top: `key: value` lines between `---` marks (`id`, `name`, `version`, `kind`, `author`, `license`, `requires`, `entry`), then Markdown that describes the package. `entry` names its library script.
- **An extension folder** as OpenXTalk installs one, with a `manifest.xml` (and usually an `api.lcdoc`). Its name, title, author, version, license, type, requirements, properties, and the Inspector's notes on them are read into the package's record, its `api.lcdoc` into its docs, and its icon and guide are noted (see [`packageInfo`](packageInfo.function.md)). A script-only library in the folder runs. Its compiled LiveCode Builder module (`module.2.lcm`) is **never run**: the load goes on without it and `the result` says `compiled LiveCode Builder code isn't run`. A widget the engine has a stand-in for (the browser, the SVG icon, the piano, ...) is drawn by that stand-in; any other gets a part kind of its own, drawn as a gray box, with the manifest's properties and their defaults, so `create widget "w" as "<id>"` makes one and scripts can get and set them.
- **A zipped package**: an `.xtpkg` (a package folder, zipped) or an `.lce` (an extension folder, zipped, as OpenXTalk and LiveCode install one). It is read in memory, never unpacked to disk, and loads as its folder would; its files may be at the archive's top or in one folder that holds them all. Its record's `format` is `package archive` or `extension archive`, `archive` is the file's path, and its icon, guide, and library file are named as the archive's path, a slash, and the name inside it. Only stored and deflated entries are read; an encrypted or damaged archive, one split over several disks, or one with a name that would leave its folder is refused, and `the result` says why. This needs the compression module, which `xt` and the web page have; a program built without it says so.

Loading puts the package in the message path, sends it `libraryStack`, then sends `extensionInitialize` if its script handles it. Unloading sends `extensionFinalize` if its script handles it, takes it out of the message path, sends `releaseStack`, and removes its part kinds. `libraryStack` and `releaseStack` travel the message path, so every library already loaded hears them too, as in OpenXTalk: a library that answers them should check `the target`.

A package that `requires` another (one id a line, or comma-separated in `package.md`) loads only after that one; OpenXTalk's own modules (`com.livecode.*`) are the engine's and need nothing. A package another loaded package requires can't be unloaded.

`the result` is empty, or says what went wrong, with OpenXTalk's strings where it has them: `module already loaded`, `module not loaded`, `module in use`, and `module format not supported` for a compiled `.lcm` file given by itself.

`with resource path` says where the package's resources are; it is `resources` in its folder otherwise (a zipped package's stay in its archive, so it has none unless one is given).

## Examples

```xtalk
load extension from data ("script" && quote & "com.example.greet" & quote & return & "function greet pWho" & return & "return" && quote & "Hello," & quote && "&& pWho" & return & "end greet")
put greet("World")
put "com.example.greet" is among the lines of the loadedPackages
unload extension "com.example.greet"
put the result is empty
unload extension "com.example.greet"
put the result
```

```output
Hello, World
true
true
module not loaded
```

## Related

[`loadedExtensions`](loadedExtensions.function.md), [`packageInfo`](packageInfo.function.md), [`start using`](start-using.command.md), [`insert script`](insert-script.command.md)
