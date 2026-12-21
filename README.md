# rsu-tools

Reads the exports of a structural analysis model and writes two files a
designer can hand over:

- **a report** (`.docx`) on the governing values of the load combinations —
  where each peak is reached, in which combination, and which element holds it;
- **a workbook** (`.xlsx`) with the bars split by mark — columns and braces,
  storey by storey, with the largest axial force of each.

No analysis program is started and no model is modified: the exports are the
whole interface. Everything the tool writes lands in `отчеты/` next to the
data folder.

The product is the window: a designer picks the folder in it and exports. The
command line is the same engine for a caller that has no window — a
continuous integration run or another program. It is not a second product.

## Build and run

```bash
cargo build --release
cargo run --release --bin rsu-tools            # window
cargo run --release --bin rsu-tools-cli -- version
```

The headless command shares the engine with the window. `mcp` and `version`
exist today; the three run commands are contracts written ahead of the code
(`docs/contracts/cli.md`) and are listed here as the target:

| Command | Writes | Today |
|---|---|---|
| `report --data <DIR>` | the `.docx` | planned |
| `split --data <DIR>` | the `.xlsx` | planned |
| `run --data <DIR>` | both | planned |
| `mcp --automation-read-root <DIR> --automation-write-root <DIR>` | automation interface | exits `3`: no tools yet |
| `version` | the version | works |

## Layout

Built today:

```
crates/core       numbers: comma, thousands, em dash for no data
crates/config     where the inputs and the outputs live
crates/model      nodes and bars
crates/ui         palette, text, screens
apps/rsu-tools    the window
apps/rsu-tools-cli  the headless front
```


```
crates/tab        readers of the text exports
crates/xlsx       workbooks in, tables out
crates/split      marks, storeys, columns and braces
crates/extremes   governing values and statistics
crates/report     the document
crates/engine     the whole run
```

The layer of every crate, present and planned, is in
layer or a lower one; below the window layer no window library.

## Development

```bash
```

The gate refuses a dirty tree and writes `target/gate/<commit>.json`. Read
wins.

## Licence

MIT. See `LICENSE`.
