## 11. Planned designs (not built; keep for reference)

**Standalone App Settings** (STA-27, maintainer, 2026-12-22): a stack where a person picks the add-in modules (text outlines first) a standalone carries, for a web `.xtstack.html` or a desktop app: `docs/design/standalone-settings.md`.

**Edit mode**, the first step of the new IDE (EDM-1 to EDM-13): `docs/design/edit-mode.md`, agreed 2026-12-04.

**Scripted parts**

```
part "Counter" extends "group"
  property count default 0
  property step  default 1

  getprop doubled
    return my count * 2
  end doubled

  setprop count to pValue
    if pValue < 0 then throw "count must be >= 0"
    store pValue in my count
    send countChanged to me
  end setprop

  contains
    button "inc" at 10,10 size 40,24
    field  "display" at 60,10 size 80,24
  end contains

  on mouseUp in "inc"
    add my step to my count
  end mouseUp
end part
```

Features to design: inheritance and mixins, visibility, declared events, property schemas with types and observers, composition from primitives, an optional `presentation native pushButton fallback drawn` line. Scripted and native-backed parts must share one object model.

**Extension package** (`extension.toml`): name, version, license, ABI version, kinds (`native`, `wasm`, `script`), per-platform binaries, declared permissions, and exports (commands, functions, parts, languages).
Native extensions initialize through `xt_ext_init(host: *const HostApi)` and register commands, functions, part kinds, and script languages by value-passing across a small stable C ABI.
WASM via `wasmi` (interpreting, for platforms without JIT).
Static registration for iOS and WASM.

**Foreign calls**: `external function sqrt(double) returns double in "libm"`, with structs, out-parameters, buffers, callbacks, varargs, and calling conventions to design. A permission layer must gate all of it.

**Script languages** register through a `ScriptLanguage` trait (`eval(code, bindings) -> Result<Value>`); candidates: QuickJS (`rquickjs`, MIT), Lua (`mlua` with vendored Lua, MIT), Rhai, AppleScript/JXA via `osascript`, PowerShell.
Blocking foreign calls run on a worker thread with an asynchronous form.

**Toolkit trait sketch**

```rust
pub trait WidgetFactory {
    fn roles(&self) -> &[Role];                       // PushButton, Checkbox, TextField, Window, ...
    fn create(&mut self, role: Role, ctx: &PartCtx) -> Box<dyn NativeWidget>;
}
pub trait NativeWidget {
    fn apply(&mut self, changes: &[PropChange]);       // engine -> widget
    fn measure(&self, q: &MeasureQuery) -> Size;       // synchronous text metrics
}
// widget -> engine: UiEvent { target: ObjId, kind: MouseUp | KeyDown | TextChanged | ... }
```

Mixing native and drawn content is hard on every toolkit; text fields should prefer drawn text for xTalk behavior (chunk selection, styled runs, formatted heights). macOS and iOS require UI on the main thread, which the suspendable VM already supports.

**Packager**: `xt build --target <triple>` copies a prebuilt per-platform runtime and appends a payload (bytecode, assets, manifest).
CI publishes runtimes as release artifacts.
Native packaging (.app, MSIX, AppImage) wraps the output.
WASM and iOS cannot `dlopen` and need static extension registration.

**Stack file**: a zip archive with one entry per stack and binary assets as separate entries, lazy loading of substacks, plus an unpacked directory form with plain-text scripts for version control, and a converter between them. The same loader reads a packaged app's payload.

**Legacy import**: Mac file and resource readers (MacBinary, BinHex, AppleSingle and AppleDouble, and resource forks built 2026-12-22 as MAF-1 to MAF-9 in `xt-macfile`; still to do: compressed resources, MacRoman and Mac Japanese to UTF-8); a HyperCard stack importer with WOBA bitmap decoding (Pierre Lorenzi's HyperCardPreview, MIT, documents the format); optional 68K XCMD/XFCN execution in an emulator using an XCmd callback table mapped onto the extension host API.
Keep each importer in its own crate so the core never depends on them.

**GPU drawing** (the maintainer's idea, 2026-12-03; later, with a drawn backend, roadmap D): where it helps, graphics should be drawn by the GPU when there is one (Metal, DirectX, OpenGL, Vulkan, WebGL), with plain drawing otherwise.
Consider **bgfx**, which has Rust bindings.
To check then: its license and its bindings', its C++ build on each system, and whether it works in the browser, as the engine is built for `wasm32-unknown-unknown` and C++ for the web usually needs Emscripten.
Compare it with `wgpu` (Rust, the same systems and the web).
Whichever it is stays in a backend behind a small interface, as the GUI toolkit does (TLK-1): never in `xt-core`.
Today's page leaves drawing to the browser, which may already use the GPU.

**LiveCode Builder (LCB) compatibility** (the maintainer's idea, from a note of 2026-12-01; later): LCB's syntax would be the ultimate level of compatibility, and perhaps its syntax and features could become part of the main language.
If libreXTalk had a canvas syntax wrapping libSkia, based on LCB's, could read and write LCB's bytecode format, and could use its binding strings, then the widgets and libraries the community has already built could be imported.
To settle first: it must stay one language, with no side-car (CLAUDE.md, Decided), and the work must come from LCB's published documentation, never the engine's source (section 4).
Until then, imported widgets are drawn as gray boxes (OXT-13).

---

**The IDE, from MetaCard's** (maintainer, 2026-12-04).
The MetaCard IDE from 2.5.1 on has the X11 license, so our IDE can reuse its stacks and scripts, unlike LiveCode's and OpenXTalk's (GPL).
Its license, its notice, and what isn't covered are in `CLEANROOM.md`.
It is written in the same dialect we import, as ordinary stacks, so running it is also a good test of the engine.
First step, before copying anything: import `mctools.mc` whole.
Today the importer stops partway through version 4.0 (2026-12-04: several backgrounds on a card, and bytes left unread).
2026-12-17: MC IDE 4.1's `mctools.mc` and `mchome.mc` import whole, clips and all (OXT-17); its startup gets past the menu bar (MNU-35), the plugins manager, and the preferences stack named by its path (SFM-9), and stops where it saves that stack as a `.rev` file, which needs the OXT stack writer (export, 5.12).
Also seen: the numbered X11 color names (`lightblue3`, `yellow2`) aren't known, `sysError()` is missing, and about 20 of its scripts don't compile yet.

**Asset libraries** (maintainer, 2026-12-17; planned).
Icons, sounds, video clips, SVG icons, cursors, patterns, color swatch lists, and parts, kept in libraries that users add, remove, and order, so imported stacks find the images they ask for and users can have their own icon sets.
A library is an ordinary stack with its name, version, source, and license, so importing a HyperCard, ToolBook, or MetaCard icon stack makes one.
A picture is looked for in the object's stack, then its `stackFiles`, then the loaded libraries in order, then the built-in ones; a library may also map icon ids to its own images ("use my image X wherever a stack asks for icon 805").
MetaCard's whole icon set (X11 license) is to be the first library (maintainer, 2026-12-17: all of it, logos included, as historical versions); it is a picture pack beside the engine since 2026-12-20 (PIC-1), the first step towards these libraries.
Libraries under other licenses (a HyperCard icon set, ToolBook's) are never bundled; users load them from a Libraries folder, by script, or in an Asset Library palette (after MetaCard's Image Library) that hears changes through the IDE's subscriptions and never polls.
A standalone carries only the libraries it uses, with their notices.
**SVG icon families (SVI-1 to SVI-4, built 2026-12-17):** `stdlib/icons.xt`: the API of OXT's and LiveCode's SVG icon library as OXT-Beyond answers it (maintainer, 2026-12-17: API compatible; observed, its GPL source not read): `iconFamilies()` (in the order added), `iconNames()`, `iconNamesForFamily()`, `getCurrentIconFamily()`, `setCurrentIconFamily()` (an unknown family is an error), `addIconFamily` (names to arrays with `svg` and `codepoint`, or to paths), `iconSVGPathFromName()`, `iconCodepointFromName()`; and the maintainer's libSVGIcons loaders `loadIconSetFromTSVFile`, `loadOXTIcons`, `loadAllIconSets`. A bare name is looked for in the current family, then the others, as OXT's SVG icon widget finds a preset (SVI-4). OXT's own built-in families (`fontawesome`, `ide`) are not shipped.
The families' files are `web/icons/*.tsv` beside the page (maintainer, 2026-12-17: files beside, not inside the page): the page fetches `icons/...` when a family is loaded (SVI-3); the single-file page carries only the small OpenXTalk set; the native IDE carries them in its page, as it does the dictionary, with their licenses (SVI-6, 2026-12-31: on Windows and Linux an app is one file, with no Resources folder).
**A picture library browser (IDE-29, asked for by the maintainer 2026-12-31, not built):** a palette like the SVG Icon Browser for sets of images: search, look, drag one into a stack, save one to a file.
  A picture may hold pixels (`text`), `svgXML`, or both, and keeps them when placed, unlike an icon, which is one path in one color.
  Sets: the MetaCard pictures (PIC-1), then the maintainer's HyperCard replacement icons when they are ready, and the images of any open stack.
  It places with `xtPlacePart` (IDE-27). To settle: whether a drop on a button sets its `icon`, and in which stack the picture is then kept, so the button still has it when its stack is opened elsewhere.
**SVI-5 (maintainer, 2026-12-20):** a new svgIcon is a star named `Star`, as OXT's widget is, but our own drawing (the Tools palette's), added to OXTide; and OXTide is the current family from the start, its file read the first time a script asks for icons.

