# Changelog

## 0.2.0

- Input for tulpa-ui 0.2: mouse down/move/up with click counts, wheel, keys with modifiers and
  typed text (`key` is the key without modifiers, `text` what it types).
- Canvas clipping (`clip`/`unclip` ops), DejaVu Sans Mono for `font_family: "mono"`, window
  title, system clipboard (arboard; an in-process clipboard when headless).
- A window close is reported to Tulpa instead of closing at once, so apps can ask about unsaved
  work.
- `Snapshot` scripts mouse, wheel and keys like tulpa-ui's Recorder.

## 0.1.0

- First release: `Window` (desktop window) and `Snapshot` (off-screen PNG) backends for tulpa-ui,
  drawn by the native `tulpa-ui-host` helper.
