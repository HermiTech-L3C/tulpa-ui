# tulpa-ui

Two [Tulpa](https://github.com/LoQiseaking69/Tulpa) registry packages by LoQiseaking69:

| Package | | |
|---|---|---|
| [`tulpa-ui`](ui) | Declarative components, typed CSS-like styles, flexbox/grid layout, HTML export, test backend | pure Tulpa, every platform |
| [`tulpa-ui-desktop`](desktop) | Desktop window and off-screen PNG backend (native helper in `desktop/host`) | desktop |
| [`tulpa-edit`](editor) | Tulpa Edit, a code editor written in Tulpa on the two packages above | desktop |

Design notes: [DESIGN.md](DESIGN.md). License: Business Source License 1.1 (see [LICENSE](LICENSE)); versions up to 0.3.0 were Apache-2.0.

```sh
tulpa pkg add tulpa-ui tulpa-ui-desktop
```

## Releasing

CI runs both packages' tests and builds `tulpa-ui-host` for linux-x86_64, linux-aarch64,
macos-x86_64, macos-aarch64 and windows-x86_64. The `release` job collects the builds into
`desktop/native/<os>-<arch>/` and uploads the package folder as an artifact; publish it with
`tulpa pkg publish` (or .RAV IDE ▸ Packages ▸ Publish) from that folder. Publish `tulpa-ui`
first, since the desktop package depends on it, then `tulpa-ui-desktop`, then `tulpa-edit`.
