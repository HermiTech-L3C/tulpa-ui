# Changelog

## 0.3.1

- License: the Business Source License 1.1 (HermiTech Holdings LLC) in place of Apache 2.0, the same model
  as Tulpa: free for personal projects, education and research; commercial use needs a commercial license;
  each version becomes Apache 2.0 four years after it is published. 0.3.0 and earlier stay Apache 2.0.

## 0.3.0

- Widgets (`src/widgets.rav`), the controls apps kept writing for themselves: `button` (normal,
  primary, danger, ghost), `chip`, `tabs`, `divider`, `title_bar`, `status_bar`, `TextField`
  (selection, mouse, clipboard, undo/redo, word moves, secret), `TextArea` (soft wrap, mouse
  selection, scrolling, undo/redo, on `TextBuffer`), `ListView` (keyboard, wheel, click, double
  click, two-line rows with badges and marks) and `FocusRing` (Tab order).
- Themes (`src/theme.rav`): `Theme` tokens, `dark()`, `light()`, `theme_from(palette)` deriving
  the tokens from six base colours, and `load_theme(path, id)` for theme library files.
- `TextBuffer` (`src/textbuf.rav`): Tulpa Edit's text buffer, shared.
- `fit_text()` (shortens with an ellipsis to a width) and `wrap_text()` (lines no wider than a width);
  `ListView` rows fit their space.
- `text_width()` and `index_at()` measure with the current backend's font while a frame is drawn,
  so Canvas widgets place carets and selections exactly.
- Hover: `hover` and `leave` events, `App.hover` (the keyed node under the pointer, re-rendering on
  change) and a `cursor` style property the backend's pointer follows; `Button` is `pointer`,
  text inputs `text`.
- `App(on_drop:)` for dropped files, `App(on_focus:)` and `App.focused`, `App.open_url(u)`.
- `Recorder` scripts `hover`, `leave`, `drop` and `focus`, and keeps the cursor and opened links.
- HTML export writes `cursor`.

### Fixed
- A `Button`'s label ignored the button's own `Style(color:)` and font: it always took the default
  colour, so a light-themed button could have an invisible label.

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
