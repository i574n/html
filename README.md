# html

Generic HTML in Spiral, in two products:

- **The repository renderer**: the `html` command renders a folder as HTML pages: a directory tree with sizes, the
  top README, and optional per-file viewer pages. Successor of [dir-tree-html](https://github.com/i574n/dir-tree-html).
- **html_ui**: a typed UI library with fine-grained signals, typed views, server rendering, hydration and islands.

Apps built on html_ui live in their own repositories.

## Layout

| Folder | What it is |
| --- | --- |
| `cli` | the `html` command |
| `html_model`, `html_inline`, `html_table`, `html_parse`, `html_render`, `html_pages`, `html_walk` | the renderer's library crates |
| `markdown` | Markdown to HTML, exported as `html_markdown` |
| `html_ui` | the UI library |
| `html_ui_bench`, `html_ui_bench_app` | keyed benchmarks of html_ui against Leptos and plain DOM, and wasm size |
| `ui_window` | a desktop window host for an html_ui app (`web` builds to wasm, `host` opens the window) |
| `build_steps` | tests of the build's own rules: compile lines, which notebooks run, the 1000-line cap on generated files |
| `scripts` | `init.ps1`, `publish.ps1`, `workflow.ps1` |

## Build

```powershell
pwsh scripts/init.ps1      # links deps/spiral to a sibling spiral checkout, cloning it when missing
pwsh build.ps1             # Cells tests, then the crates, then dist/html --self-test
pwsh build.ps1 -fast 1     # skips the Cells tests and the window check
pwsh scripts/workflow.ps1  # init, build, then publish the rendered tree
dist/html --dir <folder> --html <folder>/index.html [--viewers]
```

`build.ps1` runs the Spiral test cells through Cells first (`SPIRAL_CELLS_ROOT` points at another Cells checkout)
and stops unless they print their totals line.

## Window check

With `CI` or `UI_WINDOW_CHECK=1` set, `build.ps1` also builds `ui_window` (the web crate to wasm32 with a pinned
wasm-bindgen, then the host), opens the window, clicks the counter, and passes only when the counter shows 0 and then 1
and the host exits by itself with code 0. A failure quotes the host's `window.err`.

- **Linux**: runs under Xvfb when no display is set. Inside a nix shell, `build.ps1` adds every library folder from
  `NIX_LDFLAGS` to `LD_LIBRARY_PATH` itself, so the webkitgtk host loads without a wrapper.
- **Windows**: WebView2 with a script click; not yet a standing check.
