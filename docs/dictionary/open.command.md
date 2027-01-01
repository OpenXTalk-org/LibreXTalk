---
name: open
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-8, OXT-1 to OXT-4, MHC-1, MHC-10, SCK-1, SCK-3, SCK-4, SCK-6, STR-1, STR-3, STR-4, UNI-2, URL-8
compat: LiveCode
platforms: all
---

# open

Opens a stack file and goes to its first card.

## Syntax

```syntax
open stack <path or name> [of <stack>]
open socket [from <host:port>] [to] <host:port> [with message <message>]
open datagram socket [from <host:port>] [to] <host:port> [with message <message>]
open secure socket [from <host:port>] [to] <host:port> [with message <message>] [without verification | with verification [for host <name>]] [using certificate <file> and key <file>]
open file <path> [for [text | binary] read | write | append | update]
open process <command line> [for [text | binary] read | write | update | neither] [with callback <handler>]
```

## Description

At a restricted user level, `open stack` with a path needs the same permission as `url` when the stack isn't already open: a file the person chose, or level 6 (URL-8).

Opening a file that is already open goes to that stack, and so does the name of a stack already in memory, a substack included (`open stack "Prefs" of this stack`, the `of` read and set aside) (SFM-7, OBJ-26).

The file's contents decide how it is read, not its name: libreXTalk's own `.xtstack.html`, and OpenXTalk and LiveCode **script-only stacks** (`.livecodescript`, `.oxtscript`), which open with their name and script. OpenXTalk and LiveCode **binary stacks** (`.livecode`, `.oxtstack`, `.rev`) are recognized with their file format version; their cards and controls are read, from format 2700 on (OXT-5, OXT-8). Mac **HyperCard 2.x stacks** open with their cards in order, backgrounds, buttons, fields and their text, and scripts, with `hcAddressing` on (MHC-1, MHC-10); their pictures and icons are not imported yet. A HyperCard stack still wrapped as it traveled, in **MacBinary** (`.bin`), **BinHex** (`.hqx`), or **AppleSingle**, or on a **disk image** (DiskCopy 4.2, a bare HFS volume, or a partitioned hard disk or CD-ROM image), or in a **StuffIt** 1.5 archive (`.sit`, often `.sit.hqx`; methods 13 and 15 not yet), opens too, named for its Mac file; if the wrapper holds other stacks or files, `the result` names them (MAF-8). A stack whose file holds no name, as a HyperCard stack's doesn't, takes the file's name, without a `.stak` ending (SFM-8). When a stack from another program has something libreXTalk can't keep (a behavior, for now), `the result` lists it after `open stack`; nothing is dropped without a word.

`open socket to "example.org:80"` connects to a computer on the network (SCK-1); see [`read`](read.command.md). If it can't, `the result` says why, and the object whose script asked gets `socketError` with the socket and the reason (SCK-4). It waits up to 10 seconds for the other computer to answer.

`open secure socket` encrypts everything from the start, as `https` does; see [`secure`](secure.command.md) for its clauses (SCK-3). `open datagram socket` sends each `write` as one datagram (UDP), and reads the ones sent back (SCK-6). `from` chooses this computer's side, for all three: an address it has, a port (`":8080"`), or both.

`open file` opens a file to [`read`](read.command.md) from and [`write`](write.command.md) to (STR-1), until [`close`](close.command.md) `file`. Its name stays as written: later commands name the file the same way. `read` and `update` start with what the file holds (a file to update that doesn't exist starts empty); `write` starts empty, replacing the file when it closes; `append` adds to its end. Without `for`, it is `update`. `text` (the default) reads as text, with Windows line endings read as line breaks, and writes text as UTF-8, or in the encoding named before `text` (`for "UTF-16" text read`, any of [`textEncode`](textEncode.function.md)'s); with none named, a file that starts with a byte order mark is read and written in the encoding the mark names, and reading starts after the mark (UNI-2, as OpenXTalk's dictionary says; OpenXTalk itself was seen to keep the mark as a character); `binary` reads and writes binary data as it is. The engine holds the file's contents while it is open and writes them back when it closes, through the program it runs in, so `open file` works wherever `url "file:..."` does: real files in `xt`, and in a web page the files the person picked and the ones scripts wrote. A file that can't be opened puts the reason in `the result`, as in LiveCode; files need the same permission as `url` (URL-3).

`open process` runs a command line, through the system's shell, with pipes to write to it and read what it prints (STR-3): `read` to read its output, `write` to write to its input, `update` both, `neither` just to start it. Processes need user level 6 and the program's permission for shell commands (`xt --allow-shell`); a web page has none.

**Streaming (STR-8).** With `with callback <handler>` (or `with message`), the process's output is sent to the handler as it arrives, with no `read` and no polling loop: `on gotOutput pProcess, pData, pEnd`. `pData` is whatever has arrived since the last message, in chunks of any size, not whole lines. When the output ends, a last message comes with `eof` in `pEnd`. This is libreXTalk's own form, built in `xt` only so far; OpenXTalk's dictionary has `with message` only for sockets.

```xtalk norun
open process "ping -c 3 localhost" for read with callback "gotOutput"

on gotOutput pProcess, pData, pEnd
  put pData after field "Log"
end gotOutput
```

## Examples

```xtalk norun
open file "notes.txt" for append
write "a line" & return to file "notes.txt"
close file "notes.txt"

open process "sort" for update
write "pear" & return & "apple" & return to process "sort"
close process "sort"
```

```xtalk norun
open stack "demo.xtstack.html"
```

## Related

[`save`](save.command.md), [`close`](close.command.md)
