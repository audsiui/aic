## aic capabilities

aic is a standalone CLI toolbox.

- `aic search "query"` — web search with ranked results and text snippets.
  - `-n/--max-results`, `-s/--site`, `-m/--mode pro|realtime`, `-o/--objective`
  - `--after YYYY-MM-DD`, `--before YYYY-MM-DD`, `--snippet-len N`
  - `--context` prints model-ready numbered citations; `--json` prints raw JSON.
- `aic fetch URL...` — fetch pages and return cleaned Markdown.
  - `--max-chars`, `--prompt`, `--links`, `--images`, `--max-age-hours`
  - `--json` prints raw JSON.
- `aic config` — show effective config; `aic config --init` writes a template.
  - Override the config path with `AIC_CONFIG`.
  - Keenable key: `keenable.api_key` or `KEENABLE_API_KEY`; empty means keyless mode.
- `aic patch` — replace the marked aic capability block in a file.
- `aic update [--force]` — update aic to the latest release.

Use `aic --help` or `aic <command> --help` for the full option list. Prefer `--json` when the output will be parsed; use `--context` when the results are being handed to a model.
