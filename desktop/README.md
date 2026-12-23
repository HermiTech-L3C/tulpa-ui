# tulpa-ui-desktop

A desktop window backend for [tulpa-ui](../ui). Tulpa keeps all the UI logic (components,
state, layout, hit testing); a small native helper, `tulpa-ui-host`, rasterizes tulpa-ui display
lists with an embedded font and reports mouse and keyboard input.

```tulpa
import "tulpa-ui" as ui
import "tulpa-ui-desktop" as desktop

let count = ui.state(0)
fn view() {
    ui.Column([ui.Text(f"Count: {count.get()}"),
               ui.Button("+", on_click: |e| count.update(|n| n + 1))], style: ui.Style(padding: 16, gap: 8))
}
ui.App(view: view, title: "Counter", width: 320, height: 160).run(desktop.Window())
```

It reports clicks, mouse drags (`mousedown`/`mousemove`/`mouseup`), the wheel and keys with
modifiers and typed text, clips Canvas content, draws a monospace face for
`Style(font_family: "mono")` (DejaVu Sans Mono), sets the window title and reads and writes the
system clipboard (X11, Wayland, macOS, Windows). It reports hover (with the pointer taking the
shape `Style(cursor:)` asks for), files dropped on the window and focus changes, and
`Window.open_url(u)` opens links with the platform's handler.

`Snapshot(width:, height:)` renders off-screen with the same rasterizer and metrics and saves
PNGs (`save_png(path)`): use it in tests, CI and docs. `examples/snapshot.rav` writes one.

## How it works

`Window.open()` starts `tulpa-ui-host` with `proc::start` and exchanges JSON lines with it:
frames (`{"op": "frame", "ops": [...]}`), pictures for image ops (`put_image`, sent once per
key as base64 RGBA), text measurement requests (cached), title and
clipboard and cursor requests, and events (`click`, `mousedown`, `mousemove`, `mouseup`,
`hover`, `leave`, `wheel`, `resize`, `key`, `drop`, `focus`, `close`). A window close is reported, not acted on, so the app can ask about unsaved work
first. The helper is Rust (winit, softbuffer, tiny-skia, fontdue;
source in `host/`) and ships prebuilt for each platform under `native/<os>-<arch>/`, so
installing the package installs only the build for your machine.

Set `TULPA_UI_HOST=/path/to/tulpa-ui-host` to use a helper you built yourself
(`cargo build --release` in `host/`).

## Capabilities

`proc` (to start the helper) and `native` (the helper binaries). The registry's scan can't see
inside native code; the helper's full source is in `host/`, and the release builds come from the
repository's CI.

On Linux the helper loads X11 or Wayland and libxkbcommon at run time (`libxkbcommon-x11-0`
on Debian/Ubuntu for X11).

## Platforms

Builds: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64 (from CI).
Tulpa Field (Android/iOS) and embedded targets use other backends.

## License

Business Source License 1.1 ([LICENSE](LICENSE)), © 2026 HermiTech Holdings LLC: free for personal
projects, education and research; commercial use, including shipping applications built on it,
needs a commercial license from HermiTech Holdings LLC; each version becomes Apache 2.0 four years
after it is published. Versions 0.3.0 and earlier were published under Apache 2.0 and stay
available under it. The embedded DejaVu Sans and DejaVu Sans Mono fonts are under the Bitstream Vera license
(`host/fonts/LICENSE-DejaVu.txt`).
