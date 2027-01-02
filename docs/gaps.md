# Known gaps

What is left to build or finish, as of 2026-12-31 (with pull request #605).
It was made by comparing the dictionary, `docs/syntax-origins.md`, the design notes, and the engine's list of OpenXTalk properties it doesn't have (`crates/xt-core/src/unbuilt-properties.txt`).
Words were looked up in the dictionary and the source, not each tried in a script, so check one before starting on it.
Take a line out when it is built.

The sections are in the order suggested for building: first what stacks are likely to need, last what may never be needed.

## 1. Under way or already agreed

- **MIDI ports** are built (MID-1 to MID-8); takes too (MID-11 to MID-13); left: trying them on Windows and Linux, and the tracks, titles, and lyrics of a `.mid` file.
- **Data grids**: forms are built (DGR-1 to DGR-9); tables too (DGR-10 to DGR-15); rows of different heights (DGR-16), new grids in the Tools palette (DGR-17, DGR-18), and rows dragged to another line (DGR-20) too; left: reordering columns by dragging, stripes below the last row, and DataGrid 2's swiping, animation, and edit mode's control at the left of a row.
- **Debugger:** a Debug button on errors (`traceError`), arrays as a tree, breakpoints kept between sessions.
- **Internet library:** `libURLSetFTPMode`, `libURLSetSSLVerification`, `libURLMultipartFormData`, and the other settings; `httpProxy`, `ftpProxy`.
- **Standalone App Settings** (STA-27): choosing what a standalone carries.
- **Asset libraries:** icons, sounds, patterns, and color swatches that people add and order.
- **Card Navigator**, with scrolling.
- **The cause of the 152 GB page** of 2026-12-31: a limit (STA-32) contains it, but the cause isn't known.

## 2. Commands and functions that are missing

- **Recording on Windows**, and in formats other than WAV. (Recording is built elsewhere: REC-1 to REC-7.)
- **Encryption:** `encrypt`, `decrypt`, `the cipherNames`, signing and verifying, secure sockets, `the sslCertificates`. (Digests such as `messageDigest` are built.)
- **Printing:** `print link`, `print bookmark`, `revPrintText`, `revPrintField`, `revPrintReport`, `revShowPrintDialog`, and the printer's properties (`printerName`, `availablePrinters`, `printCopies`, `printRanges`, `printDuplex`, ...). Pages print as pictures, so a PDF's text can't be selected.
- **Text:** `normalizeText`, `the formattedStyledText`.
- **Network names:** `hostAddress`, `hostNameToAddress`, `the networkInterfaces`.
- **Files and system:** `aliasReference`, `create alias`, `longFilePath`, `revCopyFile`, `revMail`, `revGoURL`, `umask`, and the Windows registry (`queryRegistry`, `setRegistry`, `deleteRegistry`).
- **Other programs:** Apple events (`request appleEvent`), `revRunAppleScript`, `the alternateLanguages`. `do ... as` runs shells, and JavaScript in the page; other languages aren't built.
- **Serial ports:** `open driver`, `the serialControlString`.
- **Fonts** (maintainer, 2027-01-01: wanted, for language research and preservation, where a script is often in no installed font): web fonts (WOFF); `textOutlines` of joined and right-to-left letters. Goal (maintainer, 2027-01-01): better than OXT with styles and widths, where its handling is a little wonky: every weight and width a family has (Light, Condensed), not only bold and italic, and measured as drawn.
- **XML and databases:** messages while reading XML; databases other than SQLite; `revZip...` names for archives.
- **Animation library:** `revRotatePoly` and its relations.
- **Processes in the Mac app:** `open process` and `read from process` work in `xt` only.

## 3. Words that work in part

| Word | What is missing |
|---|---|
| `windowShape` | the Mac app's separate windows; clicks in the cut-out parts |
| `clipboardData` | one format isn't made from another |
| `threeD`, `borderPattern`, `shadowPattern`, `focusPattern` | some kinds of control (images, players, scrollbars) |
| `backdrop` | patterns |
| `intersect`, `within` | `intersect` ignores its threshold |
| `measureText` | the `"bounds"` mode |
| `msg` | chunks of the message box as a container |
| `repeatDelay`, `repeatRate` | scrollbars don't repeat on their own |
| `dragSpeed`, `typingRate`, `syncRate`, `lookAndFeel`, `pattern` | kept, but nothing uses them |
| `mouseRelease` | sent only for list fields |
| `play pause`, `play resume`, `play step` | for a videoClip that `play` started |
| dates with `system` | in `xt`, the English form, not the system's |
| `raiseWindows` | kept, but nothing uses it |
| Clicks sent by script in a field | the text clicked is estimated for proportional fonts |
| Browser parts | `go back`, `go forward`, and pages from other sites can't be reached in a web page |

Another 30 or so entries say `status: partial` for small reasons: `grep -l "^status: partial" docs/dictionary/*.md`.

## 4. Properties not built

Of 390 names on the engine's list, about 110 have a dictionary entry already and work on some kind of object. About 280 have none. By group:

- **Worth building for imported stacks:** `magnify`, a palette to edit an image pixel by pixel.
- **Of EPS objects, which are never coming:** `boundingBox`, `xOffset`, `yOffset`, `xScale`, `yScale`, `scaleIndependently`.
- **SuperTalk's** `fillBack`, the second color of a fill's pattern.
- **Image animation and paint settings:** `constantMask`, `multiEffect`, `textArrows`.
- **Sound:** `beepDuration`, `beepLoudness`, `beepPitch`, `beepSound`, `soundChannel`, `leftBalance`, `rightBalance`, `audioPan`.
- **Status menus and icons:** `iconMenu`, `statusIcon`, `statusIconMenu`, `statusIconToolTip`.
- **Waiting on a decision:** `explicitVariables` and its like (strict and lenient modes), `securityPermissions`, `secureMode`.
- **Probably never:** color maps and X11 settings (`colorMap`, `privateColors`, `remapColor`, ...), QuickTime and QuickTime VR (`nodes`, `hotSpots`, `pan`, `tilt`, `zoom`, `dontUseQT`, ...), the compositor's settings, web server sessions (`sessionID`, ...), LiveCode's license and IDE properties (`revLicenseInfo`, ...).

## 5. Larger work

- **Import:** compressed Mac resources; HyperCard's styled text and resources to check against `docs/design/mhc-import.md`; a card's shared groups from OpenXTalk.
- **Export to OpenXTalk:** the browser widget, clips that aren't 8- or 16-bit WAV.
- **Native windows:** steps 3 to 5, and Windows and Linux.
- **Packages:** the permission questions when one is installed (PKG-9).
- **Foreign calls:** declaring a C function in a script, and callbacks.
- **LiveCode Builder:** compiled `.lcm` modules never run; widgets are stand-ins or gray boxes. Paused or later.
- **Toolkit backends:** real AppKit, Win32, and GTK controls.
- **Globals in a script file:** `global` outside the handlers reaches the handlers below it in an object's script (VAR-4), but not in a plain `.xt` file run with `xt run`.
- **Engine:** the bytecode cache, script-defined syntax, a `no_std` core, the Wii.
- **Mobile:** nothing of `mobileControlCreate` and its relations.
- **MetaCard's IDE:** about 20 of its scripts didn't compile when last tried (2026-12-17).

## 6. To check on other systems

- Speech on Windows, Linux, and in Safari.
- Keypad Enter and the default button in OpenXTalk.
- The `xt` tests don't run on FreeBSD; it is only built there.
