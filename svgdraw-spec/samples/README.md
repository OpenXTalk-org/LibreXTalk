# Samples for the compiled drawing format specification

Written for the specification on 2026-12-05 by Claude (Anthropic, Opus 5.5), for Seth Morrow. The six SVG files are new; none is taken from any project. They exist only to show the bytes the compiler writes. Section 14 of the specification says what each one shows and gives the SHA-256 of every file.

## How they were made

- Engine: `server-community` from the OpenXTalk-Beyond v0.2.8-dp.3 release (Linux x86-64), with the release's revXML external.
- Compiler: the drawing library (`com.livecode.library.drawing`) from the OpenXTalk-Beyond repository at commit 92576850, loaded into that engine.
- Each `compiled/NAME.lcd` is exactly what `drawingSvgCompile(the SVG text)` returned, with no options, except:
  - `compiled/clip.lcd`: compiled with the option `clip`;
  - `compiled/clip-without-option.lcd`: `clip.svg` compiled with no options.
- Compiling the same SVG again gives byte-identical files (checked three times on 2026-12-05).
- `drawing-samples.livecode` is a stack saved by the same engine (header `REVO7000`): one card with six images named `minimal`, `shapes`, `paths`, `gradients`, `clip` and `longpoly`, each set to the compiled file of the same name. It is for testing a stack importer from end to end; section 3 of the specification walks through the record of the image `minimal`.

## What each one shows

| SVG | Shows |
|---|---|
| `minimal.svg` | the smallest useful drawing: the full starting state and one rectangle (every byte explained in 14.1) |
| `shapes.svg` | a viewBox, every simple shape, current colour, dashes on and off, a rotated polygon |
| `paths.svg` | every path command, relative commands made absolute, all four arc flag combinations |
| `gradients.svg` | linear, radial and conical gradients, bounding-box and user-space units, reflect spread |
| `clip.svg` | the clip operations (with the `clip` option) and what happens without it |
| `longpoly.svg` | a 40-point polygon, which the compiler writes as a path |
