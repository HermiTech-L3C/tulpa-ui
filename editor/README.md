# Tulpa Edit

A code and text editor written entirely in Tulpa, on [tulpa-ui](../ui) and
[tulpa-ui-desktop](../desktop). It is also tulpa-ui's reference app: the tab bar, find bar,
panel and status bar are components, and the text area, file explorer and output are Canvases.

```sh
tulpa pkg add tulpa-edit          # or run from this folder with tulpa_modules/ in place
tulpa main.rav [FILE[:LINE[:COL]] | FOLDER]...
```

## Features

- **Tabs** with unsaved markers; closing or quitting with unsaved work asks first
  (Save / Don't save / Cancel).
- **Editing**: undo/redo (typing merges into word-sized steps), selection with Shift and the mouse
  (double-click a word, triple-click a line, drag, gutter drag for lines), auto-indent, block
  opening on Enter between brackets, bracket and quote pairing, Tab/Shift+Tab indent and outdent,
  line comments, duplicate, move and delete lines, select next occurrence, clipboard (whole line
  when nothing is selected), middle-click paste.
- **Find and replace**: incremental search, match count, match case, replace one or all (one undo
  step), F3 / Shift+F3.
- **Navigation**: command palette (every command, fuzzy matched, with its shortcut), go to file
  (fuzzy over the project), an open/save-as path browser with Tab completion, go to line[:col],
  go to matching bracket, a file explorer, Ctrl+1…9 for tabs.
- **Display**: syntax highlighting for Tulpa (`.rav`), Python, Rust, JavaScript/TypeScript,
  C/C++/Java/Go, shell, TOML/INI/YAML, JSON and Markdown; current line, indent guides, bracket
  pairs, occurrences of the selected word, find matches, a scrollbar with error and cursor marks,
  zoom (Ctrl+= / Ctrl+-, Ctrl+wheel).
- **Tulpa**: F5 runs the current `.rav` file and streams its output into the panel (Shift+F5
  stops it); F7 and every save of a `.rav` file run `tulpa check` and underline syntax errors.
  Clicking `file.rav:LINE:COL` or `line N` in the output jumps there.
- Files: LF and CRLF kept as found, tabs shown at 4 columns, binary and very large files refused.

## Shortcuts

| | |
|---|---|
| Ctrl+Shift+P / F1 | Command palette |
| Ctrl+P | Go to file |
| Ctrl+O | Open file or folder |
| Ctrl+N, Ctrl+S, Ctrl+Shift+S, Ctrl+Alt+S | New, save, save as, save all |
| Ctrl+W, Ctrl+Tab, Ctrl+Shift+Tab | Close, next and previous tab |
| Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z | Undo, redo |
| Ctrl+F, Ctrl+H, F3, Shift+F3 | Find, replace, next, previous |
| Ctrl+G | Go to line |
| Ctrl+D | Select word, then next occurrence |
| Ctrl+L | Select line |
| Ctrl+/ | Toggle line comment |
| Ctrl+Shift+D, Ctrl+Shift+K | Duplicate line, delete line |
| Alt+Up, Alt+Down | Move line |
| Ctrl+] , Ctrl+[ | Indent, outdent |
| Ctrl+M | Matching bracket |
| Ctrl+B, Ctrl+J | Explorer, output panel |
| F5, Shift+F5, F7 | Run, stop, check |
| Ctrl+Q | Quit |

## Layout

| File | |
|---|---|
| `main.rav` | Entry point: builds the editor and opens a `tulpa-ui-desktop` window |
| `src/app.rav` | `make_editor(args)`: the editor and its tulpa-ui `App` (also used by the tests) |
| `src/buffer.rav` | Lines, cursor and selection, undoable edits, motions, line commands, search |
| `src/syntax.rav` | Per-language lexers with line state; a per-buffer highlighting cache |
| `src/editor.rav` | Tabs, files, overlays, find/replace, explorer, run/check, keys, mouse, commands |
| `src/view.rav` | The window as tulpa-ui components and Canvas painters |
| `src/field.rav` | One-line text input |
| `tools/snapshot.rav` | Renders the editor off-screen to a PNG (optionally after scripted input) |
| `dist/` | A launcher script and a `.desktop` entry for installing it as a system app |

## Tests

```sh
mkdir -p tulpa_modules && cp -r ../ui tulpa_modules/tulpa-ui && cp -r ../desktop tulpa_modules/tulpa-ui-desktop
tulpa test tests/*_test.rav          # buffer, syntax, and the whole editor through tulpa-ui's Recorder
TULPA_UI_HOST=../desktop/host/target/release/tulpa-ui-host tulpa tools/snapshot.rav out.png main.rav
```

## Capabilities

`fs` (open and save files, list folders) and `proc` (run and check `.rav` files with the
interpreter it runs under, `os::exe()`, or `$TULPA_EDIT_TULPA`). The window helper comes from
tulpa-ui-desktop (`proc`, `native`).

## License

Business Source License 1.1 ([LICENSE](LICENSE)), © 2026 HermiTech Holdings LLC: free for personal
projects, education and research; commercial use, including shipping applications built on it,
needs a commercial license from HermiTech Holdings LLC; each version becomes Apache 2.0 four years
after it is published. Versions 0.1.0 and earlier were published under Apache 2.0 and stay
available under it.
