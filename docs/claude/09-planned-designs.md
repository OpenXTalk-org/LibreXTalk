## 11. Planned designs (not built; keep for reference)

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

**Extension package** (`extension.toml`): name, version, license, ABI version, kinds (`native`, `wasm`, `script`), per-platform binaries, declared permissions, and exports (commands, functions, parts, languages). Native extensions initialize through `xt_ext_init(host: *const HostApi)` and register commands, functions, part kinds, and script languages by value-passing across a small stable C ABI. WASM via `wasmi` (interpreting, for platforms without JIT). Static registration for iOS and WASM.

**Foreign calls**: `external function sqrt(double) returns double in "libm"`, with structs, out-parameters, buffers, callbacks, varargs, and calling conventions to design. A permission layer must gate all of it.

**Script languages** register through a `ScriptLanguage` trait (`eval(code, bindings) -> Result<Value>`); candidates: QuickJS (`rquickjs`, MIT), Lua (`mlua` with vendored Lua, MIT), Rhai, AppleScript/JXA via `osascript`, PowerShell. Blocking foreign calls run on a worker thread with an asynchronous form.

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

**Packager**: `xt build --target <triple>` copies a prebuilt per-platform runtime and appends a payload (bytecode, assets, manifest). CI publishes runtimes as release artifacts. Native packaging (.app, MSIX, AppImage) wraps the output. WASM and iOS cannot `dlopen` and need static extension registration.

**Stack file**: a zip archive with one entry per stack and binary assets as separate entries, lazy loading of substacks, plus an unpacked directory form with plain-text scripts for version control, and a converter between them. The same loader reads a packaged app's payload.

**Legacy import**: Mac file and resource readers (MacBinary, BinHex, AppleDouble, resource forks, compressed resources, MacRoman and Mac Japanese to UTF-8); a HyperCard stack importer with WOBA bitmap decoding (Pierre Lorenzi's HyperCardPreview, MIT, documents the format); optional 68K XCMD/XFCN execution in an emulator using an XCmd callback table mapped onto the extension host API. Keep each importer in its own crate so the core never depends on them.

**LiveCode Builder (LCB) compatibility** (the maintainer's idea, from a note of 2026-12-01; later): LCB's syntax would be the ultimate level of compatibility, and perhaps its syntax and features could become part of the main language. If libreXTalk had a canvas syntax wrapping libSkia, based on LCB's, could read and write LCB's bytecode format, and could use its binding strings, then the widgets and libraries the community has already built could be imported. To settle first: it must stay one language, with no side-car (CLAUDE.md, Decided), and the work must come from LCB's published documentation, never the engine's source (section 4). Until then, imported widgets are drawn as gray boxes (OXT-13).

**Native dialogs, files, and menus in `xt-app`** (started, not built): `answer file`, `ask file`, and `answer folder` show the system's dialogs and give real paths; `url "file:..."`, `save stack`, and `open stack` use the disk; and the front stack's menubar becomes the system's menu bar. The page's half is `web/native.mjs` on the branch `native-dialogs-start`: JSON requests with an `id` over `window.ipc.postMessage`, answered through `xtNative.reply`. Still to do: the Rust half in `apps/xt-app` (today it answers only `fit` and `fonts`, sent as lines of text, not JSON), connecting it to the page, and new rule numbers, as the STA-4 in that file now means frameless windows.

---

