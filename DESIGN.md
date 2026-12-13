# tulpa-ui design

## Goals and constraints

- A third-party package: public Tulpa APIs only, no changes to the compiler or the language.
- Declarative components in the style of SwiftUI, Jetpack Compose and Flutter: the UI is a
  function of state, rebuilt when state changes.
- A small, typed set of CSS-like properties with no cascade and no selectors.
- One layout engine, one renderer interface, several backends.

## Shape

```
view() ──► Node tree ──layout()──► LayoutBox tree ──paint()──► display list ──► Backend
  ▲                                     │                                         │
  └──── State.set() ◄── handler ◄── hit() ◄──────────────── click/resize/key ◄────┘
```

- **Nodes** are plain structs (`kind`, `style`, `children`, `text`, `on_click`, `key`).
  Components are functions that return Nodes, so composition is function composition.
- **State** is explicit (`state(v)`). After any handler the whole view function runs again.
  There is no virtual-DOM diff: at UI sizes, rebuilding and re-laying-out is cheap and
  removes a class of stale-state bugs. Keys exist for hit testing and tests, not reconciliation.
- **Styles** are a struct with one field per property, so an unknown property fails at
  construction with the language's own "has no field" error. `init()` validates every value.
  `tools/check.rav` does the same statically on source text.

## Layout engine: why pure Tulpa

The brief suggested evaluating Taffy or Yoga through FFI. Tulpa has no foreign-function
interface for packages: native code ships as per-platform executables called through `proc::`
(the registry's `native` capability). A layout engine across a process boundary would need a
round trip per text measurement and per frame, and would make the core package
platform-specific (an install without a build for that platform is refused). So the engine is a
flexbox/grid subset in Tulpa: portable to every platform Tulpa runs on, including Tulpa Field,
and fast enough for UI trees of hundreds of nodes. A native engine could later sit behind the
same `layout()` signature.

Algorithm (per container): measure children's preferred sizes (`measure`, recursive), resolve
flex bases, break lines when wrapping, distribute free space by `grow` or remove overflow in
proportion to `shrink × basis`, clamp to min/max, size the cross axis (stretch or preferred),
then position with `justify` and `align`. Grids size px/% tracks first, then `auto` tracks to
their content, then share the rest among `fr` tracks; items auto-flow row by row around
explicitly placed ones.

## Renderer interface

```tulpa
interface Backend {
    fn open(self, title, width, height)
    fn size(self)                                  # [w, h] in logical pixels
    fn measure(self, text, size, weight, family)   # [w, h] of one line
    fn present(self, ops)                          # display list
    fn poll(self, timeout)                         # events since last call
    fn close(self)
}
```

The display list is two kinds of plain dicts (`rect`, `text`) with absolute coordinates, colors
as hex strings and an opacity. It is deliberately dumb so a backend can be written in an
afternoon in any language and fed over a pipe, a socket or an FFI later.

| Backend | Status |
|---|---|
| Desktop window (`tulpa-ui-desktop`: winit + softbuffer + tiny-skia + fontdue helper over JSON lines) | Done |
| Off-screen PNG (`tulpa-ui-desktop` `Snapshot`) | Done |
| HTML/CSS export (`to_html`) | Done (static; handlers aren't exported) |
| Test recorder | Done |
| .RAV IDE live preview | Planned: the IDE runs the view headless and paints the display list in a Qt widget (the same JSON ops) |
| Tulpa Field | Planned: a `tulpa::host` module that paints ops on a Compose/SwiftUI canvas |
| Embedded framebuffer | Planned: a Tulpa rasterizer for small RGB565 panels, using the same ops |

## Input and custom painting (0.2)

- Events: `click`, `mousedown`/`mousemove`/`mouseup` (the node that receives `mousedown` captures
  the mouse until `mouseup`), `wheel`, `key` (`key` without modifiers for shortcuts, `text` for
  typing, `ctrl shift alt meta repeat`), `resize`, `close`. Keys go to one app-level handler;
  components route them to whatever has focus, which keeps focus a plain piece of state.
- `Canvas(draw)` is the escape hatch for content that isn't a tree of boxes (a text editor's
  lines, charts, games): `draw(box)` returns display-list ops, which paint() wraps in
  `clip`/`unclip` so they can't spill out of the box. Backends that don't clip still draw
  correctly when content fits.
- Backends may add `set_title`, `clipboard_get` and `clipboard_set`; the App calls them when
  present.

`editor/` (Tulpa Edit) is the reference app for these: tabs, find bar and status bar are
components; the text area, explorer and output panel are Canvases.

## Known limits

Single-line text in `Text` (no wrapping), no images, no layout-level scrolling containers
(scrolling is done in a Canvas), no IME composition, and no animations. Each is additive to the
display list and event set.
