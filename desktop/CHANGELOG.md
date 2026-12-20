# Changelog

## Unreleased

- Images: `Window.put_image(key, w, h, rgba_base64)` and `Snapshot.put_image(...)` hand the host
  a picture once (straight-alpha RGBA, base64); `{"op": "image", "key": k, "x", "y", "w", "h"}`
  draw ops (`ui.image_op`) then draw it scaled into that rectangle, under the current clip.
  The host keeps up to 256 pictures; `{"op": "image_drop", "key": k}` forgets one.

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
