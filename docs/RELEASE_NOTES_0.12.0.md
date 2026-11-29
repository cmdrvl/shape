# Shape 0.12.0 (draft)

## What changes for users

Shape now preserves the original decimal text when it classifies cells and keys. On a two-row
JSONL key probe containing `9007199254740992.1`/`.2` and `9007199254740993`/`.4`, released 0.11.0
reported `COMPATIBLE` (exit 0); 0.12.0 reports `INCOMPATIBLE` (exit 1) because the distinct key
texts no longer collapse through binary floating-point parsing. The same probe as CSV remained
`INCOMPATIBLE` (exit 1) in both versions.

JSONL numbers within the bounded exact-decimal grammar that 0.11.0 rejected at its JSON parser
boundary are now accepted. For a same-file JSONL probe containing `1e400` and `2e-400`, 0.11.0
returned a refusal (exit 2) and 0.12.0 returned `COMPATIBLE` (exit 0). Numbers outside the
bounded grammar still refuse: the `1e1025` probe returned exit 2 in both versions, while 0.12.0
reports the typed `E_UNSUPPORTED_VALUE` input refusal rather than the old generic JSON parse
detail. CSV `1e400`/`2e-400` remains accepted in both versions; its type report changes from
zero numeric columns to one numeric column.

These changes affect input classification, key overlap and their downstream verdicts. Outside the
exact-decimal probes above, the `shape.v0` report schema, exit-code meanings, redaction defaults,
explicit output, profile and lock receipts, capsule format, witness record shape, and
diagnostic/operator surfaces remain unchanged in the measured cases. The exact-decimal changes
can intentionally change the resulting verdict and output hash while retaining those contracts.

## Verification performed

- Downloaded `shape-v0.11.0-x86_64-apple-darwin.tar.gz` and verified it with the published
  `SHA256SUMS` (`shasum -a 256 -c SHA256SUMS --ignore-missing`).
- Compared that binary with a build of `origin/main` at `c9bbb46` plus the post-release commits
  in the range `v0.11.0..origin/main` (`6a6e2c5`, `353e6c5`, `c9bbb46`, `f871bc4`, `173dbf0`,
  `def534f`, `d1d7edf`).
- Compared compatible and incompatible pairs across all 25 old/new combinations of CSV, TSV,
  JSONL, Parquet and XLSX, in human and JSON modes, default and `--explicit`: 200/200 cases were
  byte-identical between released 0.11.0 and the pre-bump 0.12.0 build. The same matrix used
  `--no-witness` so the report bytes were directly comparable.
- Compared seven refusal cases (unsupported Parquet value, wrong Parquet content, missing input,
  ambiguous workbook, unknown sheet, empty input and ambiguous dialect) in four display modes:
  28/28 were byte-identical, with exit 2 in every case.
- Compared `--help`, `--version`, `--describe`, `--schema`, `--robot-triage`, `capabilities
  --json`, `robot-docs guide`, and all four `doctor` JSON surfaces: 11/11 were byte-identical.
- Compared profile and lock runs in human/JSON, default/explicit modes: 8/8 were byte-identical.
  Capsule reports and manifests were byte-identical for the checked compatible run. Witness
  semantic fields were unchanged; `binary_hash` and run `id` differed as expected between the
  released archive and the local debug build, while `output_hash`, outcome and exit code matched.

The comparison was run on the Intel macOS release asset and the local debug build. It did not
verify release artifacts on Linux, ARM macOS, or Windows, or a future Homebrew formula after
publication.
