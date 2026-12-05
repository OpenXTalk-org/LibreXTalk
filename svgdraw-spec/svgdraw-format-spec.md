# Compiled drawing ("SVGDrawCompile", "LCD") format: functional specification

2026-12-05 · Written by Claude (Anthropic, Opus 5.5) and reviewed by Claude (Anthropic, Fable 5.2) for Seth Morrow, to answer OpenXTalkPaul's request for a description of the data that `drawingSvgCompile` puts into image controls, so that a stack importer can read it.

## 1. Provenance and clean-room note

- **Written by:** Claude (Anthropic, model Opus 5.5), working for Seth Morrow on his xTalk projects, on 2026-12-05.
- **Reviewed by:** Claude (Anthropic, model Fable 5.2), for Seth Morrow, on 2026-12-05. The review re-read the source for every section, corrected the statements listed at the end of section 13, ran 29 more tests on the released engine so that most statements that had only been read are now observed, and compared the text with the source's comments again.
- **Role:** the "dirty side" of a clean-room process, the same arrangement as the `.lcm` specification of 2026-12-03. The writer and the reviewer read GPL-licensed source. This document is meant to carry only facts about the data format, and about how the reference engine draws it, to a team that has not read that source.
- **Sources read:**
  - The OpenXTalk-Beyond source tree (GPLv3) at commit 92576850 (2026-12-04): the engine's drawing player in its graphics library, the parts of the image object that store, size and draw a drawing, and the drawing script library (the SVG compiler and its decoder, `drawingDecode`). The review also read the two commits of 2026-11-01 that changed the player, for section 12.
  - The repository's CHANGELOG.md, for the version history in section 12.
  - The OpenXTalk-Beyond v0.2.8-dp.3 Linux x86-64 release: its server engine (`server-community`) and its revXML external.
- **Method:**
  1. Each statement was read from the source, or seen in the output of the released engine, or both.
  2. Six SVG files written for this document (section 14) were compiled with the drawing library on the released server engine. Every byte of the seven compiled files is accounted for by the layout given here.
  3. A decoder written from this layout was run over all seven files. Its output was compared, value by value, with what the library's own `drawingDecode` returns for the same files. All seven matched.
  4. Behaviour was checked by building drawings by hand, setting them into an image on the released engine, and reading back the pixels it drew (section 11).
  5. Section 13 lists which statements were observed in this way and which rest on reading alone.
- **What is in this document:** byte layouts, field order and meaning, encodings, what each operation does when drawn, error behaviour, how the SVG compiler chooses what to write, and worked hex examples, all in new words.
  - Operation names in this document are invented for it. Where an operation sets an SVG property, it is named after that property (`fill-opacity`, `stroke-linejoin`), because that is what it means.
  - Names that a script can see (`drawingSvgCompile`, `drawingDecode`, `drawingSvgDecompile`, `the text of image`, `the paintCompression`) are public, documented names.
- **What is not in it:** no source code, no pseudo-code derived from the source, no comments copied from it, and no names of the source's internal functions, types, constants or variables.
  - The review compared the text with the comments and string literals of those source files, phrase by phrase. The runs of five words still shared are numbers, SVG attribute names, script names, and wording of the library's public dictionary entries.
- **Not handed over:** while checking this document the writer built a decoding tool and a small test harness with knowledge of the source. They are kept in a separate folder (`svgdraw-spec-dirty-side-only`) and must not be given to the clean side. Hand over only this file and the `samples` folder beside it.
- **Not legal advice.** Whether this process is enough for any purpose is for the people running the clean room, and their counsel, to judge.

Suggested entry for a CLEANROOM.md log:

> 2026-12-05. Dirty-side specification of the compiled drawing format ("LCD", version 0) that drawingSvgCompile writes and image controls store, written by Claude (Anthropic, Opus 5.5) and reviewed by Claude (Anthropic, Fable 5.2) for Seth Morrow. Sources: the OpenXTalk-Beyond source (GPLv3, commit 92576850) and its CHANGELOG, and the behaviour of the v0.2.8-dp.3 server engine on compiled and hand-built drawings. Contains format facts, worked hex examples, observed drawing behaviour, and six sample SVG files written for the spec with their compiled forms. Contains no code or comments from the source. Handed over by: (name, date). Received by: (name, date).

## 2. Scope and conventions

**In scope:**

- The bytes of a compiled drawing: what `drawingSvgCompile(svgText)` returns, what an image holds after `set the text of image ... to` those bytes, and what is saved in a stack file for that image.
- Where those bytes sit in a saved stack file, and how to tell them from PNG, GIF, JPEG and the engine's own run-length pixel data.
- How the reference engine draws each operation, so that an importer can show a drawing as the engine does, or convert it to SVG or to pixels.
- The patterns the reference compiler writes, so that a new compiler can write data the engine accepts.

**Out of scope:**

- SVG parsing, CSS and the parts of SVG the compiler does not understand (such as text, filters, masks, patterns and embedded images). The compiler leaves those out, so they never reach the data.
- The rest of the stack file format. Section 3 gives only the part of the image record that carries the data.
- The graphics library underneath the engine. Where its behaviour matters (gradients, joins, anti-aliasing) this document says what was seen, not how it is done.

**Conventions:**

- Byte values and offsets are hexadecimal, such as `4C` or offset `0058`. Counts and indices in prose are decimal.
- "float" means an IEEE 754 single-precision number, 4 bytes. "u32" means an unsigned 32-bit integer.
- Inside a drawing, every float and u32 is **little-endian** (section 4). Inside a stack file, the integers around a drawing are **big-endian**, as everywhere else in that file. Section 3 shows both side by side.
- Indices start at 0.
- "The reference" means the OpenXTalk-Beyond engine and drawing library named in section 1.
- "Observed" means seen on the released engine during the tests. "Read" means taken from the source and not confirmed by a test.
- MUST and SHOULD have their usual meaning for a conforming reader.

## 3. Where drawings live

### In a running engine

- `drawingSvgCompile(svgText [, options])` returns a drawing as binary data. `drawingSvgCompileFile(path [, options])` does the same for a file. On failure the data is empty and `the result` holds a message.
- `set the text of image "X" to myDrawing` makes the image show the drawing. `the text of image "X"` gives back exactly the same bytes (observed).
- The engine decides that data is a drawing when its first three bytes are `4C 43 44` (ASCII "LCD"). It checks this before it tries any picture format. Any other data is treated as a picture file (read).
- `the paintCompression of image "X"` is `pict` for an image that holds a drawing (observed). The name is historical; the data is not a Macintosh PICT.
- The image's natural size (`the formattedWidth`, `the formattedHeight`) is the drawing's width and height rounded **up** to whole pixels (observed: a drawing 10.2 wide makes an image 11 wide).
- An image that holds a drawing keeps it as vectors. Resizing the image scales the drawing (section 10). Painting on the image with the paint tools turns it into pixels (read).

### In a saved stack file

A drawing is saved inside the image object's record, in the same place and the same way as a PNG, GIF or JPEG file that an image holds. Only the compression bits of the image's flags word tell them apart.

**The flags word.** In the samples stack (stack file format 7.0) the image record begins with the object type byte `0E`, the id (u32), the name (a 16-bit length, then that many bytes), then a 32-bit flags word, all big-endian. An importer that already reads image records knows where the flags word is in each format version. Within it:

| Bits (mask) | Meaning |
|---|---|
| `00060000` (bits 17 and 18) | 0: run-length pixels; 1: GIF; 2: JPEG; 3: PNG |
| `00400000` (bit 22) | the data is a drawing |

For a drawing, bit 22 is set and bits 17 and 18 are clear. The mask of all compression bits together is `00460000`. Observed: an image holding the `minimal` sample saved with flags `00 40 09 40`; the same image holding a 10 x 10 PNG saved with `00 06 09 40`. A reader SHOULD still check the first three bytes of the data for "LCD". The property name `pict` suggests that bit 22 once marked Macintosh PICT data, so a very old stack might carry something else under it (a guess; no such file was examined, and the source read here treats bit 22 only as a drawing).

**The data.** When the image is not a reference to a file (that is another flags bit, which a stack importer already handles for pictures), the record continues, after the fields every control has, with:

| Field | Size | Notes |
|---|---|---|
| repeat count | 2 bytes | only when the image's repeat-count flag is set (read); it was not set on any image here |
| data size | u32, big-endian | the number of bytes of the drawing |
| data | that many bytes | the drawing, exactly as section 4 describes, little-endian inside |
| mask size | u32, big-endian | always 0 for a drawing |
| (no saved pixel size) | | a drawing never writes the extra width and height that run-length images may carry |
| hot spot x, y | 2 + 2 bytes | as for any image |

This is the same sequence that a PNG image writes, so an importer that already reads PNG images from stacks needs only to route the data to a drawing reader when bit 22 is set.

**Observed example.** From `samples/drawing-samples.livecode`, saved by the v0.2.8-dp.3 server engine (header `REVO7000`), the record of the image named `minimal`:

```
008B  0e                    object type: image
008C  00 00 03 eb           id 1003
0090  00 07 6d 69 6e 69 6d 61 6c      name "minimal"
0099  00 40 09 40           flags: bit 22 set (drawing), bits 17-18 clear
009D  ...                   the fields every control has (rect and so on)
00AC  00 00 00 59           data size, big-endian: 89
00B0  4c 43 44 00 ...       the 89 bytes of compiled/minimal.lcd (section 14.1)
0109  00 00 00 00           mask size 0
010D  00 01 00 01           hot spot 1, 1
0111  0e ...                the next object (image "shapes")
```

## 4. Container layout

A drawing is a fixed header, a table of floats, and a stream of opcode bytes:

| Offset | Size | Field |
|---|---|---|
| 0 | 3 bytes | Signature `4C 43 44` ("LCD") |
| 3 | 1 byte | Format version. Only `00` exists. |
| 4 | float | Width, the drawing's natural width in its own units |
| 8 | float | Height |
| 12 | u32 | Scalar count, *S* |
| 16 | *S* floats | The scalar table |
| 16 + 4*S* | u32 | Opcode byte count, *B* |
| 20 + 4*S* | *B* bytes | The opcode stream |

- The total length MUST be exactly 20 + 4*S* + *B*. The reference refuses a drawing with any byte after the opcode stream, or one that is too short for the counts it gives, and draws nothing at all (observed for a trailing byte).
- **Byte order.** The reference writes the header numbers, the scalars and both counts in the byte order of the machine that compiled the drawing, and reads them in the order of the machine that draws it. Every platform the engine runs on is little-endian, and every file examined is little-endian. A reader MUST read little-endian. (A big-endian writer would make data no engine reads correctly. None is known to exist.)
- **Version.** A version byte other than `00` is refused: nothing is drawn, and the image does not even take the drawing's size (observed: a version `01` drawing made a 128 x 32 image with nothing in it).
- **Width and height** MUST NOT be negative. A negative one is refused and nothing is drawn (observed: a width of -10 drew nothing, and the image reported a width of 65526). If either is 0, nothing is drawn (observed for width 0) and the image is that size.
- Nothing in the header counts shapes, and there is no index. The only way to find the shapes is to run the opcode stream from the start.

### Two cursors

A reader keeps two positions:

- the **opcode cursor**, which starts at the first byte of the opcode stream and moves forward one byte for each opcode, sub-opcode and count byte it reads;
- the **scalar cursor**, which starts at the first float of the scalar table and moves forward one float each time an operation takes a number.

Operations take their numbers from the scalar cursor in the order this document lists them. Numbers are never addressed by index, and nothing in the opcode stream says how many scalars an operation uses: that follows from the opcodes alone. The compiler writes the scalars in exactly the order they are taken, so the two streams run in step.

Scalars left over at the end are not an error (observed). Running out of scalars, or of opcode bytes, in the middle of an operation is an error (section 11).

## 5. Primitive encodings

### Opcode bytes

Every opcode, and every sub-opcode (the kind of a paint, a transform, a spread method, a fill rule, a line join or a line cap), is one unsigned byte. Each family has its own table, given in sections 7 to 9. A byte above the last value of its table is an error.

### Counts

Four places carry a count in the opcode stream: a dash list, a polyline's and a polygon's number list, and a gradient's number of stops. A count is an unsigned integer written in groups of 7 bits, **least significant group first**:

- each byte carries 7 bits of the value in its low bits;
- the top bit (`80`) is set on every byte except the last;
- the value is the sum of each byte's low 7 bits shifted left by 7 times its position (0 for the first byte).

This is the encoding often called unsigned LEB128. Examples:

| Value | Bytes |
|---|---|
| 0 | `00` |
| 2 | `02` |
| 63 | `3F` |
| 64 | `40` |
| 80 | `50` (the same value written with a redundant second group, `D0 00`, is also read as 80) |
| 127 | `7F` |
| 128 | `80 01` |
| 300 | `AC 02` |

- The reference reads at most four bytes (28 bits). A count whose fourth byte still has the top bit set is an error (observed).
- The reference compiler writes the shortest form. Readers SHOULD accept redundant zero groups, as the reference does (observed: a polygon with count `D0 00` drew all 40 of its points).
- **Older engines read counts differently** (section 12). Values up to 63 fit in one byte and read identically under both schemes, and the compiler now avoids larger point lists (section 10.9), so a reader that follows this section reads every drawing the reference draws.

### Scalars

A scalar is one float from the scalar table. The tables below give each scalar a role:

| Role | Meaning |
|---|---|
| coordinate | any value, in the current user space |
| length | a distance; meant to be 0 or more |
| unit | a value meant to be from 0 to 1 (a colour channel, an opacity, a gradient offset) |
| angle | degrees |

The reference does not check any of these ranges (read). It passes the numbers to its graphics library as they are. A reader SHOULD do the same, and clamp only where its own drawing code needs it.

Floats are single precision. A value written as 0.1 comes back as 0.100000001490116. `drawingDecode` rounds every number to 4 decimal places when it reads; the worked examples here do the same.

## 6. The machine model

Drawing a drawing means running its opcode stream from the start with a **current state** and drawing each shape with that state. The state holds:

| Part | Set by | Value a reader should start with |
|---|---|---|
| transform | `transform` | identity |
| fill paint | `fill-paint` | opaque black |
| fill opacity | `fill-opacity` | 1 |
| fill rule | `fill-rule` | non-zero |
| stroke paint | `stroke-paint` | none |
| stroke opacity | `stroke-opacity` | 1 |
| stroke width | `stroke-width` | 1 (see below) |
| line join | `stroke-linejoin` | miter (see below) |
| line cap | `stroke-linecap` | butt |
| dash list | `stroke-dasharray` | none (solid) |
| dash offset | `stroke-dashoffset` | 0 |
| miter limit | `stroke-miterlimit` | 4 (see below) |
| clip | the clip operations | none |

- Attribute operations change one part of the state and draw nothing. The state persists from shape to shape until it is changed again.
- Shape operations draw one shape with the current state, at once. There is no grouping, no nesting and no "end of shape" marker apart from the end of a path.
- **Starting values are not part of the format.** The reference does not set the state when a drawing starts: the drawing begins with whatever state the surface it is drawn on happens to have (read). On a fresh surface, as when an image's pixels are read, that was opaque black fill, no stroke, and a stroke width that drew one pixel wide (observed); the other values in the table are the fresh surface's (read), and its line join and miter limit are not SVG's (read: bevel, 0). The compiler does not rely on any of this. It writes every part of the state before the first shape, except the transform when it is the identity and the dash list when it is none (observed in every sample).
  - A **writer** MUST set every part of the state it depends on before its first shape, as the compiler does.
  - A **reader** SHOULD start from SVG's initial values (the table, with stroke width 1, miter join and miter limit 4), as `drawingDecode` does. For any drawing the compiler made, the starting values never show.
- **End.** The stream ends at the `end` opcode (`00`). Bytes after it are never read. If the stream runs out without an `end`, everything before is still drawn (observed); the reference treats it as an error only for its own bookkeeping.

## 7. Main operations

| Code | Name | Operands (opcode stream) | Scalars taken | Effect |
|---|---|---|---|---|
| `00` | end | none | none | Stops the drawing. |
| `01` | transform | a transform (8.1) | 0 or 6 | Sets the current transform. |
| `02` | fill-paint | a paint (8.2) | depends on the paint | Sets the fill paint. |
| `03` | fill-opacity | none | 1 unit | Sets the fill opacity. |
| `04` | fill-rule | one fill rule byte (8.4) | none | Sets the fill rule. |
| `05` | stroke-paint | a paint (8.2) | depends on the paint | Sets the stroke paint. |
| `06` | stroke-opacity | none | 1 unit | Sets the stroke opacity. |
| `07` | stroke-width | none | 1 length | Sets the stroke width. |
| `08` | stroke-linejoin | one line join byte (8.5) | none | Sets the line join. |
| `09` | stroke-linecap | one line cap byte (8.6) | none | Sets the line cap. |
| `0A` | stroke-dasharray | a count *n* | *n* lengths | Sets the dash list. *n* = 0 means solid (observed). |
| `0B` | stroke-dashoffset | none | 1 length | Sets the dash offset. |
| `0C` | stroke-miterlimit | none | 1 (meant to be 1 or more) | Sets the miter limit. |
| `0D` | rect | none | x, y, width, height | Draws a rectangle. |
| `0E` | rounded-rect | none | x, y, width, height, rx, ry | Draws a rectangle with elliptical corners of radii rx, ry. |
| `0F` | circle | none | cx, cy, r | Draws a circle. |
| `10` | ellipse | none | cx, cy, rx, ry | Draws an axis-aligned ellipse (in user space). |
| `11` | line | none | x1, y1, x2, y2 | Draws a straight line. |
| `12` | polyline | a count *n* | *n* coordinates | Draws an open polyline through *n*/2 points, x then y for each. |
| `13` | polygon | a count *n* | *n* coordinates | Draws a closed polygon through *n*/2 points. |
| `14` | path | path opcodes (section 9), ending with the path `end` | as the path opcodes say | Draws a path. |
| `15` | clip-begin | none | none | Starts a clip path (section 10.7). |
| `16` | clip-end | none | none | Ends the clip path and applies it. |
| `17` | clip-restore | none | none | Removes the clip and restores the state saved at clip-begin. |

- The count of a polyline or polygon counts **numbers** (two for each point). It MUST be even; an odd count is an error (observed).
- Codes `15` to `17` were added by OpenXTalk-Beyond (section 12). Any code above `17` is an error.
- In a shape operation, x and y are coordinates; width, height, r, rx and ry are lengths.

## 8. Sub-encodings

### 8.1 Transform

A transform is one byte, then its scalars:

| Byte | Kind | Scalars |
|---|---|---|
| `00` | identity | none |
| `01` | affine | a, b, c, d, e, f |

The six numbers have SVG's `matrix(a b c d e f)` meaning: a point (x, y) maps to (a·x + c·y + e, b·x + d·y + f).

The compiler writes `00` in two cases: as the operation `01 00`, when a shape with no transform follows a shape that had one (observed), and inside a gradient whose whole gradient transform works out to the identity (read). Before the first shape it writes no `transform` operation at all when there is none to apply. An affine transform equal to the identity is legal.

### 8.2 Paint

A paint is one byte, then what that kind needs:

| Byte | Kind | Then |
|---|---|---|
| `00` | none | nothing |
| `01` | solid colour | four channel scalars, each 0 to 1, in R, G, B, A order |
| `02` | linear gradient | a gradient body (8.3) |
| `03` | radial gradient | a gradient body (8.3) |
| `04` | conical gradient | a gradient body (8.3), then 3 scalars: fx, fy, fr |
| `05` | current colour | nothing |

- Colour channels are from 0 to 1. The compiler writes a channel of an 8-bit SVG colour as that value divided by 255, so `#808080` is 0.502 (0.50196...).
- **Opacity is kept apart from the colour.** A solid colour's alpha and the `fill-opacity` (or `stroke-opacity`) both apply: what is drawn has opacity alpha × opacity. Observed: alpha 0.5 with fill opacity 0.5 drew at one quarter. The compiler writes alpha 1 for every SVG colour (it reads `#rgb`, `#rrggbb`, `rgb()` and colour names, none of which carries an alpha); only a solid-colour paint server's `solid-opacity` makes it less (read). SVG's `fill-opacity` goes into the opacity operation.
- **Current colour** stands for the image's colour, chosen when it is drawn (section 10.6).
- Any other byte is an error.

### 8.3 Gradient body

Shared by the three gradient kinds:

| Part | Encoding |
|---|---|
| spread method | one byte: `00` pad, `01` reflect, `02` repeat |
| gradient transform | a transform (8.1) |
| number of stops, *n* | a count (section 5) |
| stop colours | 4 × *n* channel scalars: R, G, B, A for stop 1, then R, G, B, A for stop 2, and so on |
| stop offsets | *n* unit scalars, in stop order |

Note that all the colours come first and all the offsets after them. For a conical gradient, its three extra scalars (fx, fy, fr) come after the offsets.

Section 10.5 says what the gradient transform and the conical numbers mean.

### 8.4 Fill rule

`00` non-zero, `01` even-odd. Any other byte is an error.

### 8.5 Line join

`00` bevel, `01` round, `02` miter. Any other byte is an error.

### 8.6 Line cap

`00` butt, `01` round, `02` square. Any other byte is an error.

## 9. Path operations

After a `path` opcode (`14`), the opcode stream holds path opcodes until a path `end`. Every point is absolute: the compiler turns SVG's relative commands into absolute ones, and the format has no relative form.

| Code | SVG equivalent | Scalars taken |
|---|---|---|
| `00` | end of the path | none |
| `01` | `M` move to | x, y |
| `02` | `L` line to | x, y |
| `03` | `H` horizontal line to | x |
| `04` | `V` vertical line to | y |
| `05` | `C` cubic Bézier | x1, y1, x2, y2, x, y |
| `06` | `S` smooth cubic | x2, y2, x, y |
| `07` | `Q` quadratic Bézier | x1, y1, x, y |
| `08` | `T` smooth quadratic | x, y |
| `09` | `A` arc, large-arc 0, sweep 0 | rx, ry, rotation, x, y |
| `0A` | `A` arc, large-arc 1, sweep 0 | rx, ry, rotation, x, y |
| `0B` | `A` arc, large-arc 0, sweep 1 | rx, ry, rotation, x, y |
| `0C` | `A` arc, large-arc 1, sweep 1 | rx, ry, rotation, x, y |
| `0D` | `Z` close the subpath | none |

- **Arc flags are in the opcode.** SVG's two arc flags are not scalars. The four arc codes stand for the four combinations; an arc's scalars are only rx, ry, the x-axis rotation in degrees, and the end point.
- Any path code above `0D` is an error.
- A path may contain several subpaths. A path whose first command is not a move starts from (0, 0) (observed).
- The whole path is drawn (filled, then stroked) when its `end` is reached, as one shape.

Section 10.8 gives the rules for the smooth commands, `H`, `V` and arcs.

## 10. How the reference draws

### 10.1 Coordinates and size

- A drawing's units map to the image like this: the rectangle from (0, 0) to (*W*, *H*), where *W* and *H* are the drawing's width and height rounded up to whole numbers, is stretched to fill the image's rectangle. With the image at its natural size this is one unit per pixel (observed). When the image is resized, the drawing on screen is scaled in x and y separately to fill it (read). Reading a resized drawing image's pixels with `the imageData` scales it a second time (observed; open item 2).
- Anything drawn outside (0, 0)-(*W*, *H*) is cut off by the image's edges (read).
- Drawing is anti-aliased (observed).
- An image's angle and flip apply on top, as for any image (read).

### 10.2 Shapes

- **Every shape is filled and then stroked**, with the current fill and stroke. A paint of none skips that half. There is no per-shape choice of fill only or stroke only beyond that.
- A **line** is filled too, which draws nothing because it has no area; the compiler gives lines SVG's default black fill all the same (observed in `shapes`).
- A **polyline** is filled as if it were closed, as in SVG (observed), and its stroke is left open (read).
- A **rounded rectangle** whose radii are more than half its width or height is drawn with the radii reduced to fit (observed: a 10 x 10 rectangle with radii 20 drew as a circle). The compiler does not reduce them itself.
- A **circle** and an **ellipse** are in user space, so a transform can turn them.

### 10.3 Transform

- **The `transform` operation replaces the current transform. It does not combine with it** (observed: a scale of 2 followed by a translation of (5, 5) drew an untransformed 2 x 2 rectangle moved by (5, 5)). The compiler always writes the whole transform of each element, including its parents' transforms and any viewBox scaling.
- The transform maps a shape's coordinates into drawing units (section 10.1).
- Stroke widths and dash lengths are in user space, so they scale with the transform.

### 10.4 Opacity, fill rule, strokes

- Fill opacity multiplies the fill paint's alpha, and every gradient stop's alpha (both observed); stroke opacity does the same for the stroke (read).
- The fill rule applies to every shape filled after it, including polygons and paths with several subpaths.
- Line join, line cap, miter limit, dash list and dash offset have their SVG meanings. The compiler writes a dash list of odd length as it is, without doubling it (read); the reference then draws it as SVG would, repeating the list (observed: the one-entry list `3` drew 3 on, 3 off).
- A stroke width of 0 draws a hairline one pixel wide, unlike SVG, where it draws nothing (observed, also on a compiled SVG with `stroke-width="0"`).

### 10.5 Gradients

A gradient is defined in its own **gradient space** and placed by its gradient transform, which maps gradient space into the user space of the shape. The drawing's current transform then applies on top (observed: under a scale of 2, a gradient 10 units long spanned 20 pixels).

- **Linear:** offset 0 is at the line x = 0 and offset 1 at the line x = 1 of gradient space; the colour of a point depends only on its x in gradient space. Observed in `gradients`: red at the left of the first rectangle, half-transparent blue at its right.
- **Radial:** offset 0 is at the centre (0, 0) of gradient space and offset 1 on the circle of radius 1 around it. Observed: white at the centre of the second rectangle, black at its edge.
- **Conical** (an SVG radial gradient whose focal point or focal radius differs from its centre): the extra scalars are the focal point (fx, fy) and focal radius fr, in gradient space, where the outer circle is centred at (0, 0) with radius 1. In SVG, offset 0 belongs to the focal circle and offset 1 to the outer circle. **The reference draws it the other way round**: offset 0 at the outer circle and offset 1 at the focal circle (observed, three ways: the `gradients` sample showed its last stop's colour at the focal point and its first at the rim; a hand-made conical gradient with its focal point at the centre drew the reverse of the same radial gradient; and one with its focal point moved to the left showed its last stop's colour there). This is a quirk of the reference, likely a bug. A reader that wants to look like the engine reverses the ramp; one that wants to look like the SVG should not. Note that `drawingSvgDecompile` writes such a gradient out as an SVG radial gradient with fx and fy, which a browser draws the SVG way, so the engine and the decompiled SVG disagree.
- **Stops:** between two stops the colour is interpolated; before the first stop and after the last, spread method decides: pad keeps the end colour, reflect mirrors the ramp, repeat repeats it.
- **How the compiler builds the gradient transform** (useful for a compiler, and for turning a gradient back into SVG):
  - for a linear gradient from (x1, y1) to (x2, y2), the transform is `matrix(x2-x1, y2-y1, y2-y1, x1-x2, x1, y1)`: gradient x runs from the start point to the end point. (The second axis is perpendicular to the first and does not change the colour.)
  - for a radial gradient with centre (cx, cy) and radius r: `matrix(r, 0, 0, r, cx, cy)`, and for a conical one fx' = (fx - cx)/r, fy' = (fy - cy)/r, fr' = fr/r.
  - with `gradientUnits="objectBoundingBox"` (SVG's default), that matrix is first put in the shape's bounding box: the result is the bounding-box matrix `matrix(w, 0, 0, h, left, top)` times the matrix above. An SVG `gradientTransform` goes between the two.
  - Observed in `gradients`: the linear gradient `x1=0 x2=1` on a 30 x 40 rectangle at (0, 0) became `matrix(30, 0, 0, -40, 0, 0)`; the radial gradient at 50 % on the rectangle at (35, 0) became `matrix(15, 0, 0, 20, 50, 20)`; the user-space radial gradient with centre (85, 20), radius 15 and focus (80, 15) became `matrix(15, 0, 0, 15, 85, 20)` with focal point (-0.3333, -0.3333) and radius 0.

### 10.6 Current colour

`05` (current colour) takes its colour from the image when it is drawn: the image's effective **background** colour (`backColor`, inherited from the card and stack when the image has none), fully opaque (observed: setting the image's backColor to red drew red; setting its foreColor did nothing; with neither set, the server engine drew grey 192, 192, 192). If the image has a background pattern, the paint draws nothing (observed). An importer should take the image's own or inherited background colour from the stack.

### 10.7 Clips

The three clip operations work together:

1. `clip-begin` saves the whole state (every attribute and the clip) and sets the current transform to the identity. The shapes that follow, up to `clip-end`, are **not drawn**: their outlines are collected into the clip path, each under the transform current when it is drawn.
2. `clip-end` makes the new clip the overlap of the old clip and the collected outlines. The current transform stays whatever it was when the last outline was collected.
3. Shapes after `clip-end` are drawn inside the clip.
4. `clip-restore` gives back the state and clip that `clip-begin` saved, including the transform.

Rules (all observed):

- The clip path is the union of the outlines collected, and it always uses the non-zero rule: a `fill-rule` operation, before the `clip-begin` or among the clip path's shapes, makes no difference to it.
- Fill, stroke and the other attributes do not affect the clip path; only the geometry and the transforms do.
- A `transform` among the clip path's shapes stays in force after `clip-end`, until the next `transform` or the `clip-restore`.
- A `clip-begin` inside a clip path (between `clip-begin` and `clip-end`) is ignored: it saves nothing, and the shapes after it go into the same clip path. The first `clip-end` ends that clip path.
- A `clip-end` with no clip path being made, and a `clip-restore` with no `clip-begin` to match, are ignored.
- A second `clip-begin` ... `clip-end` after a `clip-end` narrows the clip to the overlap of the two. Each `clip-begin` needs its own `clip-restore`; after the first `clip-restore` the first clip alone is in force again.
- `clip-restore` gives back the attributes too: a fill set after `clip-begin` is gone after it.
- A clip that is never restored does no harm; the shapes drawn under it are clipped as usual.
- A translation set before `clip-begin` did not move the clip path's shape, because `clip-begin` resets the transform.

Because `clip-begin` resets the transform and `clip-restore` restores the old state, the compiler writes the whole state again after each of them (observed in `clip`).

### 10.8 Path details

- `H` and `V` keep the other coordinate of the current point.
- After `Z`, the current point is the start of the subpath.
- `S` reflects the second control point of the previous command about the current point when the previous command was `C` or `S`; otherwise its first control point is the current point. SVG's rule.
- `T` reflects the control point of the previous command when the previous command was `Q` or `T`; otherwise its control point is the current point. SVG's rule. Observed on the released engine: the second `T` of `Q T T` curved. (Engines before OpenXTalk-Beyond 0.2.7-rc.6.12 lost the control point after a `T`, so a second `T` in a row drew a straight line: section 12.)
- Arcs follow SVG's endpoint rules: radii too small to reach the end point are scaled up until they do; an arc with a zero radius is a straight line (observed); an arc whose end point is the current point draws nothing; negative radii count as positive (the last three read). The rotation is in degrees.

### 10.9 What the compiler writes

This section is about the reference compiler (`drawingSvgCompile`), not the format. A new reader should not depend on it; a new compiler can copy it.

- **The whole state before the first shape, then only changes.** Before each shape the compiler compares the state that shape needs with the state it last wrote, and writes an operation for each part that differs. Before the first shape that is every part except an identity transform and an empty dash list.
- **The order of those attribute operations carries no meaning.** It comes from the order the compiler happens to keep its state in. It was the same in every run, but it differs between drawings (compare `minimal` and `paths`). A reader MUST NOT depend on it.
- **A dash list returns to solid** with `0A 00` (count 0), as in `shapes`, and **a transform returns to none** with `01 00` (observed on a test SVG).
- **Point lists of 32 points or more** (whose count would be 64 or higher) become one path instead: it starts at the first point, runs in straight segments through the rest, and is closed when the shape was a polygon (observed in `longpoly`: 40 points became one `path`). So every count the compiler writes fits in one byte, which old engines read correctly too.
- **Clip operations** are written only when the caller passes the `clip` option. Without it, a clipped element is drawn unclipped and no clip operation appears (observed: `clip` compiled without the option, `samples/compiled/clip-without-option.lcd`, is the bare rectangle).
- **Width and height** are the SVG's `width` and `height` in user units. A percentage is taken of the viewBox. A viewBox becomes a scale and translation folded into every element's transform (observed in `shapes`: a 100 x 60 viewBox on a 200 x 120 drawing put `matrix(2, 0, 0, 2, 0, 0)` on the first shape).
- **Opacity:** with the `opacity` option, SVG's group and element `opacity` ends up as a factor in each descendant shape's fill opacity and stroke opacity. There is no group opacity in the format.
- **What it leaves out:** an SVG element the compiler does not know is dropped with all its children; an unknown attribute is ignored. SVG `stroke-width="0"` reaches the data as a stroke width of 0, which the reference draws as a hairline (10.4), so an SVG that uses a zero stroke width to hide a stroke shows a thin line in the engine (observed).
- **Options** (`styles`, `opacity`, `ids`, `clip`, `gradients`, or `all`) change only which SVG features are understood. They add nothing to the format except the clip operations.

## 11. Errors

### What counts as an error

| Fault | When the reference finds it |
|---|---|
| too short for the header and the two counts it gives, or bytes after the opcode stream | before drawing |
| first three bytes not "LCD" | the data is not treated as a drawing at all |
| version byte not `00` | before drawing |
| negative width or height | before drawing |
| a main, path, transform, paint, spread, fill rule, join or cap byte beyond its table | when reached |
| a polyline or polygon count that is odd | when reached |
| a count of more than four bytes | when reached |
| the scalar table or the opcode stream runs out inside an operation | when reached |

### What happens then

- Faults found **before drawing** mean nothing is drawn. The image keeps the data: `the text` still returns it and `the paintCompression` is still `pict` (observed for a trailing byte).
- Faults found **when reached** stop the drawing there. Everything drawn before stays; nothing after is drawn (observed: a rectangle, then the byte `63`, then a second rectangle drew only the first). The shape whose operation failed is not drawn. The engine reports no error to the script.
- A path cut off without its `end`, or stopped by an unknown path code, is not drawn (observed).
- `drawingDecode` checks differently. It returns empty, with a message in `the result`, for data that is not a drawing, another version, data too short for its counts, an unknown opcode, running out of scalars or opcodes, and a stream that ends without `end`. It does not notice bytes after the opcode stream, an odd point count or a negative size (read).

A reader SHOULD draw, as the reference does, everything up to the first fault, so that a damaged stack shows what it can. A reader MAY warn.

### Observed experiments

Each was a drawing built by hand, set into an image on the v0.2.8-dp.3 server engine, and measured by reading the image's pixels back:

| Drawing | Seen |
|---|---|
| a 40-point polygon written with `13`, count `D0 00` | all 40 points drawn (5020 pixels) |
| rectangle, unknown byte `63`, rectangle | only the first rectangle |
| `transform` scale 2, `transform` translate (5, 5), rectangle 0,0 2x2 | a 2 x 2 square at (5, 5) |
| no attribute operations, rectangle | opaque black rectangle |
| `fill-paint` current colour, rectangle | the image's backColor; foreColor ignored |
| 10 x 10 drawing, rectangle 0,0 5x5, image resized to 20 x 20, read with `the imageData` | the whole 20 x 20 covered, where a quarter was expected (open item 2) |
| width 0 | nothing drawn |
| one byte after the opcode stream | nothing drawn |
| version `01` | nothing drawn; the image became 128 x 32 |
| no `end` byte | the rectangle drawn |
| two unused scalars at the end | drawn as normal |
| size 10.2 x 10.2 | image 11 x 11 |
| clip-begin, rect 0,0 5x10, clip-end, rect 0,0 10x10, clip-restore | only the left half drawn |
| `transform` translate (10, 0), clip-begin, rect 0,0 5x5, clip-end, rect 0,0 20x20, clip-restore | a 5 x 5 square at (0, 0) |
| rounded-rect 0,0 10x10 with radii 20 | a circle (80 pixels) |
| stroke red, fill none, width never set, line across | a red line one pixel wide |
| conical gradient with focal point (0,0) and radius 0, red to blue | blue at the centre, red at the rim: the reverse of the same radial gradient |
| the same with the focal point at (-0.5, 0) | blue at the focal point |
| rectangle, polygon with count 5, rectangle | only the first rectangle |
| width -10 | nothing drawn; the image reported a width of 65526 |
| rectangle, then a path with no `end` | only the rectangle |
| rectangle, then a path holding the unknown code `63`, then a rectangle | only the first rectangle |
| rectangle, then a rectangle with only two scalars left | only the first rectangle |
| rectangle, then a polygon whose count is five bytes long | only the first rectangle |
| dashes `2 2`, a line, `0A 00`, a line | the first line dashed, the second solid |
| the dash list `3`, a line 30 long | 3 on, 3 off |
| polyline (0,0) (10,0) (10,10), black fill | the triangle filled |
| a path of line, line, close with no move | the triangle from (0, 0) |
| arc with radii 0 | a straight line |
| `Q` then `T` then `T`, stroked | both `T` curves bend |
| fill alpha 0.5 and fill opacity 0.5 | drawn at a quarter (alpha 63 of 255) |
| opaque gradient and fill opacity 0.5 | drawn at half |
| `transform` scale 2, gradient 10 long, rectangle | the gradient spans 20 pixels |
| `transform` translate, `transform` `00`, rectangle | the rectangle not moved |
| current colour on an image with a background pattern | nothing drawn |
| clip path of two nested squares in one path, with `fill-rule` even-odd before the clip or inside it | the whole outer square clips: non-zero either way |
| clip-begin, rect, clip-begin, rect, clip-end, full rect, clip-restore | both rectangles clip, as one clip path |
| clip-restore, clip-end, rect (nothing to match) | the rectangle drawn |
| two clips one after the other, full rect, two clip-restores, small rect | the overlap of the two, then the small rectangle unclipped |
| the same with a full rect after the first clip-restore | clipped by the first clip only |
| clip-begin, `transform` translate, rect, clip-end, rect | the second rectangle moved too |
| fill red, clip-begin, rect, clip-end, fill blue, clip-restore, rect | red |
| a clip never restored | drawn clipped, no fault |
| an SVG with `stroke="red" stroke-width="0"`, compiled | a thin red outline |

## 12. Versions and compatibility

There has only ever been format version 0. Changes since it was introduced did not change the version byte:

| When | Change |
|---|---|
| The library's first release (its copyright line says 2017; LiveCode 9 era; read, not checked) | Format version 0 with operations `00` to `14`. |
| OpenXTalk-Beyond 0.2.7-rc.6.12 (2026-11-01) | Operations `15` to `17` (clips) added. The compiler writes them only with the `clip` option, so drawings compiled without it are unchanged. An engine from before that release halts at the first clip operation it meets, so there a drawing with clips shows only the shapes that come before it. |
| same release | The engine reads counts as section 5 says. Before, it took the low 7 bits of each byte, shifted what it had left by 8 bits for each further byte (so the first byte was the most significant), and continued as long as a byte had bit 6 (`40`) set. That gave wrong values from 64 upward, so a polyline or polygon of 32 points or more drew wrongly or not at all, and nothing after it was drawn. Values up to 63 read identically under both schemes. |
| same release | The compiler writes point lists of 32 points or more as paths (10.9). |
| same release | `T` after `T` reflects the control point (10.8). Before, only the first `T` after a `Q` curved; the next drew a straight line. |

What this means for an importer:

- **Read counts as section 5 says.** It is how the compiler has always written them, and how the current engine reads them.
- A stack saved by an older LiveCode or OpenXTalk may hold a polyline or polygon with 32 points or more. The engine that made it drew that shape wrongly, and dropped what followed; the current engine draws it as written. To look like the current engine, draw it. Matching the old misreading is possible but is not described here.
- A stack saved by an older engine never holds clip operations, unless it was edited by a newer one.
- `T` chains: draw them the SVG way, as the current engine does. The old engine's straight lines were a bug.

## 13. Evidence and open items

### How each statement was checked

**Layout: checked against every byte of real files.** Sections 4 to 9, for the seven compiled samples, and the stack-file record of section 3 for the samples stack. A decoder written from sections 4 to 9 gave the same shapes, states, paints and path data as `drawingDecode` for all seven files.

**Observed on the released engine:** everything in the table of section 11; the `paintCompression`; the natural size and its rounding; `the text` giving back the same bytes; the stack-file flags and record; the gradient colours of 10.5, including the reversed conical gradient; current colour coming from the background colour; the compiler's patterns in 10.9 (state order, dashes reset with count 0, the transform reset with `01 00`, long point lists as paths, clips only with the option, viewBox folded into the transform); that compiling the same SVG three times gave identical bytes.

**Read from the source and not tested:**

- That a drawing starts with whatever state the surface has, and the fresh surface's values other than fill, stroke and stroke width (section 6).
- How a resized image scales its drawing on screen, clipping at the image's edges, and the image's angle and flip (10.1).
- Stroke opacity; the stroke of a polyline staying open.
- The arc rules other than the zero radius. They are SVG's, and the arcs in `paths` drew without error.
- The compiler's rules that no sample shows: `solid-opacity`, an identity gradient transform written as `00`, odd dash lists left undoubled, percentages of the viewBox, the `opacity` option.
- Which faults `drawingDecode` reports.
- The repeat count in the stack-file record.
- The format's first release. (The changes of 2026-11-01 were read from their two commits.)

**Corrected by the review** (all in the first draft of the same day, which was not handed over as final):

- The offsets of the flags word in the stack-file example were two bytes early.
- Section 6 gave the reference's starting state as fixed. It is the surface's, so it is now a rule for writers and a recommendation for readers.
- The compiler does write the identity transform (`01 00`); the draft said it never did.
- The compiler never writes an alpha below 1 for an SVG colour; the draft said it carried the colour's alpha.
- A dash list of odd length draws repeated, as in SVG; the draft implied it might not.
- `drawingDecode` does not report every fault the engine refuses.
- The old count reading is described exactly, from the commit that replaced it.
- The clip path's fill rule, which was an open item, is non-zero.

### Open items

1. **The order of state operations.** A compiler need not copy it, and a reader must not depend on it. If an importer ever writes drawings back into a stack, any order works (read: the engine applies each operation as it comes).
2. **Scaling when an image is resized.** In the test, a 5 x 5 rectangle in a 10 x 10 drawing covered all of an image resized from 10 x 10 to 20 x 20 when its pixels were read with `the imageData`, where a quarter was expected. Reading the source, the pixel-reading path applies the image's resize twice, while the path that draws on screen applies it once, as section 10.1 says. The screen path was not observed (the tests ran on the server engine, which has no screen). It needs a look in the desktop IDE before an importer relies on 10.1 for resized images. Images at their natural size are not affected.
3. **Pixel exactness.** Anti-aliasing, join and cap geometry, and gradient interpolation are the graphics library's; an importer will not match the engine pixel for pixel and need not try.
4. **The conical gradient's direction** (10.5) may be fixed in a later OpenXTalk-Beyond. If it is, this section will be updated, and the data will not change.
5. **Drawings from older engines.** Every file examined was compiled by the current library. No stack saved by LiveCode 9 or an earlier OpenXTalk was examined. The compiler's output for the same SVG is said by its change notes to be unchanged apart from long point lists, but that was not tested against an old file.

## 14. Worked examples

All the files are in `samples/`. The `.svg` files were written for this document. Each was compiled on the OpenXTalk-Beyond v0.2.8-dp.3 server engine, with the drawing library at commit 92576850, with no options except where noted. `drawing-samples.livecode` is a stack saved by the same engine with one image for each of six drawings, for testing an importer end to end.

| File | Bytes | SHA-256 |
|---|---|---|
| `minimal.svg` | 121 | `0bab6fccb68a5ea7e491a4055a7f65e9095a2b336506bb51e023efb400fdb30a` |
| `shapes.svg` | 659 | `580a5259f1a5ae492ebfc37d8eab50c69ebb97f1afb80ae25171f9595fb44759` |
| `paths.svg` | 345 | `75d5e110f33f148c2cbf7641808287698c6e7bcb34af872711ca9230e8b9a645` |
| `gradients.svg` | 854 | `825d488b163a5f4a6c0973cadd3818ab47acec33ffe2479e00a021c6a68c3aee` |
| `clip.svg` | 211 | `6f3b3d0ab74c201b4f842eeaebf56230fb4be10d25721561c9ea51b7322c4ea3` |
| `longpoly.svg` | 343 | `cd9bb47c9aae91a73479efb7b5735bea2223a0291d377990e9d327b9b9242d1d` |
| `compiled/minimal.lcd` | 89 | `eaac1f0dd664dd068308c8b8434f3334346d9cfc8be5415ad335435f3959b04c` |
| `compiled/shapes.lcd` | 414 | `69ed855701e2d17565468e1139436c289c17732c4f621891b1ed8148602a7b4a` |
| `compiled/paths.lcd` | 325 | `77cabbf54d0788043dc2528aa8db78462eff22b19f80c8c454f939b80b2b9ae8` |
| `compiled/gradients.lcd` | 320 | `2ede82661febe148863faf49c7580f18da74e3cd1b52cde501aa48a10e40c27e` |
| `compiled/clip.lcd` (option `clip`) | 123 | `94378b386d4a3159a06337ae874740b7d2a20e627b40c04fa7230a422973610a` |
| `compiled/clip-without-option.lcd` | 89 | `2ab0f8885541753732a94cdca58d235b737d10eb23ec6c0756185e75bf812bcc` |
| `compiled/longpoly.lcd` | 435 | `0291bbdbb645b3a6bd177d096675be1274cee6b0e50fe00537f70e8b01a584e4` |
| `drawing-samples.livecode` | 2113 | `fb8bd4c9c4fb968b9dbd2f53b9446947d15c797d0cb0f5b00e76e67d43e4a538` |

### 14.1 `minimal`: every byte

The SVG: `<svg width="10" height="10">` holding `<rect x="1" y="2" width="3" height="4" fill="red"/>`.

```
offset  bytes         meaning
0000    4c 43 44 00   "LCD", version 0
0004    00 00 20 41   width  10.0
0008    00 00 20 41   height 10.0
000C    0d 00 00 00   13 scalars
0010    00 00 80 40   s0  = 4      miter limit
0014    00 00 80 3f   s1  = 1      stroke opacity
0018    00 00 80 3f   s2  = 1      fill opacity
001C    00 00 80 3f   s3  = 1      stroke width
0020    00 00 80 3f   s4  = 1      fill colour: red
0024    00 00 00 00   s5  = 0                   green
0028    00 00 00 00   s6  = 0                   blue
002C    00 00 80 3f   s7  = 1                   alpha
0030    00 00 00 00   s8  = 0      dash offset
0034    00 00 80 3f   s9  = 1      rect x
0038    00 00 00 40   s10 = 2           y
003C    00 00 40 40   s11 = 3           width
0040    00 00 80 40   s12 = 4           height
0044    11 00 00 00   17 opcode bytes
0048    05 00         stroke-paint: none
004A    04 00         fill-rule: non-zero
004C    0c            stroke-miterlimit      takes s0
004D    08 02         stroke-linejoin: miter
004F    06            stroke-opacity         takes s1
0050    03            fill-opacity           takes s2
0051    07            stroke-width           takes s3
0052    02 01         fill-paint: solid colour, takes s4..s7
0054    09 00         stroke-linecap: butt
0056    0b            stroke-dashoffset      takes s8
0057    0d            rect                   takes s9..s12
0058    00            end
```

20 + 4 × 13 + 17 = 89 bytes. Drawn on its own at 10 x 10, it covers exactly the 12 pixels from (1, 2) to (3, 5) (observed).

### 14.2 `shapes`: changes only, and every simple shape

`shapes.svg` has a 100 x 60 viewBox on a 200 x 120 drawing, and one of each simple shape. Its opcode stream, after the full state before the first shape (which here includes the viewBox's `transform 01 01` = `matrix(2 0 0 2 0 0)`):

```
016D  0e            rounded-rect       2 2 30 20 4 4
016E  05 05         stroke-paint       current colour
0170  0a 02         stroke-dasharray   3 1
0172  07            stroke-width       1.5
0173  02 00         fill-paint         none
0175  0f            circle             50 12 10
0176  05 00         stroke-paint       none
0178  0a 00         stroke-dasharray   (count 0: solid again)
017A  03            fill-opacity       0.5
017B  02 01         fill-paint         0, 0.502, 0, 1        (green)
017D  07            stroke-width       1
017E  10            ellipse            80 12 15 8
017F  05 01         stroke-paint       0.502, 0.502, 0.502, 1 (gray)
0181  02 01         fill-paint         0, 0, 0, 1            (SVG's default for the line)
0183  09 01         stroke-linecap     round
0185  03            fill-opacity       1
0186  11            line               2 30 98 30
0187  05 01         stroke-paint       0.502, 0, 0.502, 1    (purple)
0189  08 01         stroke-linejoin    round
018B  02 00         fill-paint         none
018D  09 00         stroke-linecap     butt
018F  12 08         polyline           count 8: 2,40 20,50 40,40 60,50
0191  05 00         stroke-paint       none
0193  04 01         fill-rule          even-odd
0195  08 02         stroke-linejoin    miter
0197  01 01         transform          1.9696 0.3473 -0.3473 1.9696 18.0591 -26.4164
0199  02 01         fill-paint         1, 0.6471, 0, 1       (orange)
019B  13 06         polygon            count 6: 70,35 95,45 70,55
019D  00            end
```

The polygon's transform is the viewBox scale times the polygon's own `rotate(10 80 45)`: the whole transform is written again, never a change to the last one.

### 14.3 `paths`: path codes and arc flags

The second and third paths of `paths.svg`:

```
0133  14 01 05 06 07 08 08 00   path: M C S Q T T, end
                                M 40 10 C 45 0 55 0 60 10 S 75 20 80 10
                                Q 85 0 90 10 T 95 20 T 97 22
013D  14 01 09 0a 0b 0c 00      path: M, then four arcs, end
                                M 10 50 A 10 5 30 0 0 30 50 A 10 5 0 1 0 50 50
                                A 10 10 0 0 1 70 50 A 10 10 0 1 1 90 50
```

The SVG wrote the last command of its second path as the relative `t2 2`, and the first two arcs of its third path as relative `a`: the data has the absolute end points (97, 22), (30, 50) and (50, 50). Each arc takes five scalars (rx, ry, rotation, x, y); its two flags are in its code: `09` (0, 0), `0A` (1, 0), `0B` (0, 1), `0C` (1, 1).

### 14.4 `gradients`: the three gradient kinds

```
012A  02 02 00 01 02   fill-paint: linear, pad, affine transform, 2 stops
                       scalars: 30 0 0 -40 0 0           (transform)
                                1 0 0 1   0 0 1 0.5    (red, then blue at half alpha)
                                0 1                    (offsets)
0132  0d               rect 0 0 30 40
0133  02 03 01 01 02   fill-paint: radial, reflect, affine transform, 2 stops
                       scalars: 15 0 0 20 50 20
                                1 1 1 1   0 0 0 1      (white, black)
                                0 1
0138  0d               rect 35 0 30 40
0139  02 04 00 01 02   fill-paint: conical, pad, affine transform, 2 stops
                       scalars: 15 0 0 15 85 20
                                1 1 0 1   0 0.502 0 1  (yellow, green)
                                0.2 1                  (offsets)
                                -0.3333 -0.3333 0      (focal x, y, radius)
013E  0f               circle 85 20 15
013F  00               end
```

The stop colours of a gradient all come before its offsets. The conical gradient's three extra numbers come last. Section 10.5 explains each transform. Drawn by the reference, the conical gradient is green at the focal point and yellow at the rim, the reverse of a browser.

### 14.5 `clip`: the clip operations

Compiled with the `clip` option:

```
0064  15        clip-begin
0065  ...       the full state (fill black and so on, as in 14.1)
0074  0f        circle 25 25 20        (the clip path's shape, not drawn)
0075  16        clip-end
0076  02 01     fill-paint 0, 0.502, 0.502, 1 (teal)
0078  0d        rect 0 0 50 50         (drawn inside the circle)
0079  17        clip-restore
007A  00        end
```

The result is a teal disc. Without the option the same SVG compiles to the full state and the bare `rect` (`clip-without-option.lcd`, 89 bytes): a teal square.

### 14.6 `longpoly`: a long point list as a path

`longpoly.svg` is one polygon of 40 points. A polygon operation would need the count 80, so the compiler writes:

```
0187  14 01 02 02 ... 02 0d 00   path: M, 39 L, Z, end   (43 bytes)
```

taking 80 scalars, two for each point. A reader must still handle `13` with a count above 63, which older compilers wrote (section 12).

### 14.7 A decoder's outline

To turn a drawing into SVG, one `<path>`, `<rect>`, `<circle>`, `<ellipse>`, `<line>`, `<polyline>` or `<polygon>` element per shape, each with the whole current state written out as attributes, is enough:

- transform as `transform="matrix(a b c d e f)"`;
- a solid colour as `#rrggbb` with its alpha multiplied into `fill-opacity` or `stroke-opacity`;
- current colour as `currentColor`, with the image's background colour as the `color` of the root;
- each gradient as a `<linearGradient>` or `<radialGradient>` with `gradientUnits="userSpaceOnUse"` and `gradientTransform` set to the gradient transform, and coordinates `x1=0 y1=0 x2=1 y2=0`, or `cx=0 cy=0 r=1` (with `fx`, `fy` and `fr` for a conical one, reversing the stops if the engine's look is wanted, 10.5);
- each clip as a `<clipPath>` of the clip's shapes with their transforms, and the shapes drawn under it wrapped in `<g clip-path=...>`;
- the root `width` and `height` from the header, with `viewBox="0 0 width height"`.

`drawingSvgDecompile` in OpenXTalk-Beyond produces this kind of SVG, and can be used to check a new decoder's output by eye. Its text is the library's own; this outline is not taken from it.
