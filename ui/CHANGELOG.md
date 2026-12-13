# Changelog

## 0.2.0

- `Canvas(draw)`: a custom-painted node whose display-list ops are clipped to its box, with
  `rect_op` and `text_op` helpers. New `clip` / `unclip` display-list ops (nested clips intersect).
- Input beyond clicks: `on_mouse` (mousedown/mousemove/mouseup with capture while a button is
  held, click count, modifiers), `on_scroll` (wheel), and `App(on_key:)` with the key, the typed
  text and modifiers.
- `App(on_close:)` can keep the window open; `App(on_tick:)` for timers and polling;
  `set_title`, `clipboard`, `set_clipboard` and `quit`.
- `Recorder` scripts mouse, wheel and keys (`mouse`, `scroll`, `key`, `type_text`) and keeps a
  title and clipboard; `key_event()` builds key events.
- `hit_box(box, x, y, field)` finds the box with a given handler.

## 0.1.0

- First release: Column, Row, Box, Grid, Text, Button, Spacer; State; App; typed Style with
  validation and a static checker; flexbox and grid layout; display lists; HTML export;
  Recorder backend for tests.
