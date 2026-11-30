---
name: open
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-6, OXT-1 to OXT-4
compat: LiveCode
platforms: all
---

# open

Opens a stack file and goes to its first card.

## Syntax

```syntax
open stack <path>
open socket [to] <host:port> [with message <message>]
```

## Description

Opening a file that is already open goes to that stack.

The file's contents decide how it is read, not its name: libreXTalk's own `.xtstack.html`, and OpenXTalk and LiveCode **script-only stacks** (`.livecodescript`, `.oxtscript`), which open with their name and script. OpenXTalk and LiveCode **binary stacks** (`.livecode`, `.oxtstack`, `.rev`) are recognized with their file format version; their cards and controls are read, from format 2700 on (OXT-5, OXT-8). When a stack from another program has something libreXTalk can't keep (a behavior, for now), `the result` lists it after `open stack`; nothing is dropped without a word.

`open socket to "example.org:80"` connects to a computer on the network (SCK-1); see [`read`](read.command.md).

## Examples

```xtalk norun
open stack "demo.xtstack.html"
```

## Related

[`save`](save.command.md), [`close`](close.command.md)
