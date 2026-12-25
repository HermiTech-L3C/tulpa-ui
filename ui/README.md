# tulpa-ui

Declarative UI for [Tulpa](https://github.com/LoQiseaking69/Tulpa): components with props, state
and event handlers, a small typed set of CSS-like style properties, and a flexbox/grid layout
engine, all written in Tulpa. Rendering goes through a backend interface, so the same app can
draw in a desktop window ([tulpa-ui-desktop](desktop)), export to HTML/CSS, or run headless in
tests.

```tulpa
import "tulpa-ui" as ui

let count = ui.state(0)

fn view() {
    ui.Column([
        ui.Text(f"Count: {count.get()}", style: ui.Style(font_size: 24)),
        ui.Row([
            ui.Button("−", on_click: |e| count.update(|n| n - 1)),
            ui.Button("+", on_click: |e| count.update(|n| n + 1)),
        ], style: ui.Style(gap: 8)),
    ], style: ui.Style(padding: 16, gap: 12))
}

# a desktop window (with tulpa-ui-desktop installed):
#   import "tulpa-ui-desktop" as desktop
#   ui.App(view: view, title: "Counter").run(desktop.Window())
print(ui.to_html(view(), title: "Counter"))      # or a static HTML page
```

Install with `tulpa pkg add tulpa-ui` (and `tulpa pkg add tulpa-ui-desktop` for windows), or from
the Packages view in .RAV IDE.

## Components

| | |
|---|---|
| `Column(children, style:, key:, on_click:)` | Vertical stack; children stretch to its width |
| `Row(children, style:, key:, on_click:)` | Horizontal stack; children centred vertically |
| `Box(children, style:, ...)` | Plain container (column layout unless styled otherwise) |
| `Grid(children, style:)` | Grid container; tracks come from `Style(columns:, rows:)` |
| `Text(text, style:, key:, on_click:)` | One line of text |
| `Button(label, on_click:, disabled:, style:, key:)` | Clickable label |
| `Spacer(grow = 1)` | Takes the free space along its parent's main axis |
| `Canvas(draw, style:, key:, on_click:, on_mouse:, on_scroll:)` | Custom-painted area: `draw(box)` returns display-list ops, clipped to the box (`rect_op`, `text_op` build them) |

Children are a list: `nil` entries are skipped and nested lists are flattened, so
`if` expressions and `map` results drop straight in. A string child becomes a `Text`.

**State and events.** `state(v)` makes a reactive value with `get()`, `set(v)`, `update(f)` and
`watch(f)`. Handlers are ordinary Tulpa functions; they receive an event dict
`{type, x, y, node}` (`node` is the clicked node's `key`). After a handler runs, the app renders
the view again. A handler that raises is reported (`app.errors`) without stopping the app.

**Input.** `on_mouse` (on `Box` and `Canvas`) receives `mousedown`, `mousemove` and `mouseup`
with `x`, `y`, `button`, `clicks` (2 = double click), the modifiers and `box` (`[x, y, w, h]` of
the node); the node that got the `mousedown` keeps the mouse until `mouseup`, so drags work.
`on_scroll` receives `wheel` events (`dx`, `dy` in pixels). Keys go to `App(on_key:)` as
`{key, text, ctrl, shift, alt, meta, repeat}`: `key` is the key without modifiers (`"s"`,
`"Enter"`, `"ArrowLeft"`, `"F5"`) for shortcuts, and `text` is what the key types (`nil` for
shortcuts), for text input.

**App.** `App(view:, title:, width:, height:, theme:, on_key:, on_close:, on_tick:)` with
`run(backend)` (event loop until the window closes), `render()` and `step()` for hosts that drive
frames themselves. `on_close()` may return `false` to keep the window open (to ask about unsaved
work); `on_tick(now_ms)` runs every step and re-renders when it returns `true` (blinking carets,
timers, polling). `set_title(t)`, `clipboard()`, `set_clipboard(t)`, `open_url(u)` and `quit()`
reach the backend's window, system clipboard and link handler.

**Hover, drops and focus.** When the pointer moves with no button held, `app.hover` is the key
of the deepest keyed node under it (a change re-renders, for hover states) and the pointer takes
the shape `Style(cursor:)` asks for there (buttons are `pointer`, text inputs `text`).
`App(on_drop:)` receives files dropped on the window (`{paths, x, y}`), and `App(on_focus:)`
the window gaining or losing the keyboard (`app.focused`).

## Widgets and themes

Ready-made controls for apps, drawn from a `Theme` so an app restyles by changing one value.
`examples/widgets.rav` puts them all on one screen (`--png out.png` draws it off-screen,
`--light` uses the light theme).

| | |
|---|---|
| `dark()`, `light()`, `theme_from(palette, name)`, `load_theme(path, id)` | Themes: tokens `bg surface panel field border sel text muted accent accent2 on_accent ok warn error`, derived from six base colours; `load_theme` reads a theme library (`{"default", "themes": [{"id", "name", "palette"}]}`, SephOS's format); `T.app()` is the `App(theme:)` value |
| `button(T, label, on_click, kind:)` | `normal`, `primary`, `danger` or `ghost` |
| `chip(T, label, tone:)`, `tabs(T, labels, active, on_select:)`, `divider(T)` | Small labels, a row of tabs, a rule |
| `title_bar(T, title, sub, actions)`, `status_bar(T, text, right)` | An app's top and bottom bars |
| `TextField(placeholder:, secret:)` | One line: caret, selection, mouse, clipboard, undo/redo, word moves; `key(e, app)` returns `"change"`, `"move"`, `"submit"` or `nil`; `view(T, focused, on_focus)` |
| `TextArea(placeholder:, wrap:)` | Many lines on `TextBuffer` (Tulpa Edit's buffer): soft wrap, mouse selection, scrolling, PageUp/PageDown, undo/redo, clipboard |
| `ListView(rows, row_h:, two_line:)` | Long lists drawn row by row: rows are `{text, sub, detail, mark, badge, bold}`; keys, wheel, click and double click; `on_select(i)`, `on_activate(i)` |
| `FocusRing(order, current)` | Which widget has the keyboard; `key(e)` moves it with Tab and Shift+Tab |
| `text_width(text, size)`, `index_at(text, x, size)`, `fit_text(text, w, size)`, `wrap_text(text, w, size)` | Text measured with the current backend's font while a frame is drawn (for Canvas widgets of your own) |

Stateful widgets are structs the app keeps; the view is rebuilt every frame from them.

## Styles

`Style(...)` takes these properties (no cascade, no selectors: a style belongs to one node;
compose with `a.merge(b)`). Text color is the one value that flows to child text that sets none.

| Group | Properties |
|---|---|
| Box model | `width height min_width min_height max_width max_height` (px, `"50%"`, `"auto"`), `padding margin` (n, `[v, h]`, `[t, r, b, l]`), `border_width border_color border_radius` |
| Flexbox | `display` (`flex`, `grid`, `none`), `direction` (`row`, `column`), `justify` (`start end center space-between space-around space-evenly`), `align`, `align_self` (`start end center stretch`), `wrap`, `grow`, `shrink`, `basis`, `gap row_gap column_gap` |
| Grid | `columns rows` (tracks: px, `"Nfr"`, `"N%"`, `"auto"`, or a count), `grid_column grid_row` (line, or `[line, span]`) |
| Color | `color`, `background` (`#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, names, `[r, g, b, a]`), `opacity` |
| Typography | `font_size`, `font_weight` (`normal`, `bold`, 100–900), `font_family`, `line_height`, `text_align` (`left center right`) |
| Interaction | `cursor` (`default pointer text grab grabbing move crosshair wait not-allowed ew-resize ns-resize nwse-resize nesw-resize`): the pointer's shape over the node, on backends that have one |

**Invalid properties fail early.**
- An unknown property is an error as soon as the `Style` is built, and every value is checked
  (enums with a "did you mean"): `Style.justify must be one of …; got 'centre' (did you mean 'center'?)`.
- Before running anything, check your sources statically. Tulpa has no compile-time hook for
  packages, so this is a separate tool:

  ```sh
  tulpa run tulpa_modules/tulpa-ui/tools/check.rav app.rav views/*.rav
  # app.rav:12:27: unknown style property 'widht' (did you mean 'width'?)
  ```

  It checks `Style(...)` calls and `style: {...}` dict literals, and exits with status 1 when
  it finds a problem, so it works as a CI step.

## Layout

`layout(root, ctx, width, height)` returns `LayoutBox`es with absolute rectangles. It implements
a flexbox subset (direction, justify, align/align_self, grow/shrink/basis, wrap, gaps, margins,
padding, borders, px/%/auto sizes, min/max) and a grid subset (px/%/fr/auto tracks, gaps,
auto-placement, `[line, span]` placement). Not yet: baseline alignment, `order`, absolute
positioning, `align-content`, and multi-line text wrapping.

Text is measured by the backend (`measure(text, size, weight, family)`), so layout uses real
font metrics in a window and an estimate (`approx_measure`) elsewhere.

## Backends

Any struct implementing the `Backend` interface (`open size measure present poll close`):

| Backend | |
|---|---|
| `tulpa-ui-desktop` `Window()` / `Snapshot()` | Native window, or off-screen PNG rendering (separate package) |
| `to_html(root, title:, background:, color:, images:, head:)` | A standalone HTML page using CSS flexbox and grid. A `Canvas` with a width and height in pixels becomes an inline SVG; `images` maps `image_op` keys to paths, URLs or `data:` URIs, and `head` is added to the page's `<head>` |
| `Recorder()` | Headless: records display lists and plays back scripted input (`click`, `mouse`, `scroll`, `key`, `type_text`, `hover`, `leave`, `drop`, `focus`, `resize`) for tests; keeps the title, clipboard, cursor and opened links |

`render_once(root, w, h)` returns the display list (`rect`, `text`, `clip` and `unclip` dicts)
for snapshots.
Planned backends: Tulpa Field, .RAV IDE live preview and embedded framebuffers; see
[DESIGN.md](../DESIGN.md).

## Examples and tests

```sh
tulpa run examples/counter.rav > counter.html
tulpa run examples/dashboard.rav
tulpa run examples/export_html.rav > settings.html
tulpa examples/widgets.rav                    # needs tulpa-ui-desktop
tulpa test tests/*_test.rav
```

## Capabilities

`fs`, used only by `tools/check.rav` to read the files you pass it. The library itself does no
I/O.

## License

Business Source License 1.1 ([LICENSE](LICENSE)), © 2026 HermiTech Holdings LLC: free for personal
projects, education and research; commercial use, including shipping applications built on it,
needs a commercial license from HermiTech Holdings LLC; each version becomes Apache 2.0 four years
after it is published. Versions 0.3.0 and earlier were published under Apache 2.0 and stay
available under it.
