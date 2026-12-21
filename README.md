# rsu-tools

Reads the exports of a structural analysis model and writes two files a
designer can hand over:

- **a report** (`.docx`) on the governing values of the load combinations —
  where each peak is reached, in which combination, and which element holds it;
- **a workbook** (`.xlsx`) with the bars split by mark — columns and braces,
  storey by storey, with the largest axial force of each.

No analysis program is started and no model is modified: the exports are the
whole interface. Everything the tool writes lands in `отчёты/` next to the
data folder.

## Build and run

```bash
cargo build --release
cargo run --release --bin rsu-tools            # window
cargo run --release --bin rsu-tools-cli -- run --data path/to/project/data
```

The headless command is the same engine the window calls:

| Command | Writes |
|---|---|
| `report --data <DIR>` | the `.docx` |
| `split --data <DIR>` | the `.xlsx` |
| `run --data <DIR>` | both |
| `mcp --automation-read-root <DIR> --automation-write-root <DIR>` | automation interface |

## Layout

```
crates/core       numbers: comma, thousands, em dash for no data
crates/config     where the inputs and the outputs live
crates/model      nodes and bars
crates/tab        readers of the text exports
crates/xlsx       workbooks in, tables out
crates/split      marks, storeys, columns and braces
crates/extremes   governing values and statistics
crates/report     the document
crates/engine     the whole run
crates/ui         palette, text, screens
apps/rsu-tools    the window
apps/rsu-tools-cli  the headless command
```

A crate depends only on a crate of the same layer or a lower one; below the

## Development

```bash
```

The gate refuses a dirty tree and writes `target/gate/<commit>.json`. Read
wins.

## Licence

MIT. See `LICENSE`.
