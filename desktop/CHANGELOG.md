# Changelog

## 0.3.1

- License: the Business Source License 1.1 (HermiTech Holdings LLC) in place of Apache 2.0, the same model
  as Tulpa: free for personal projects, education and research; commercial use needs a commercial license;
  each version becomes Apache 2.0 four years after it is published. 0.3.0 and earlier stay Apache 2.0.

## 0.3.0

- For tulpa-ui 0.3: `hover` events (the pointer moving with no button held, at most one per
  event-loop turn), `leave`, `drop` (files dropped on the window, together in one event) and
  `focus`; a `{"op": "cursor"}` request and `Window.set_cursor(name)` for `Style(cursor:)`.
- `Window.open_url(u)` and `open_url(u)`: the platform's handler (xdg-open, open, start).
- `Snapshot` scripts `hover`, `leave`, `drop`, `focus` and `resize`, and keeps the cursor and
  opened links.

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
