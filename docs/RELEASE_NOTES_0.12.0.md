# Shape 0.12.0

## What changes for users

Shape now reads numbers from their original decimal text when it classifies values and compares
keys. Before, large or high-precision JSON numbers could be rounded, so that different keys looked
the same. **A verdict can now differ from 0.11.0 on such data**, and so can the output hash.

- **Different high-precision JSONL keys are no longer merged.** In a probe with two files that
  share no key (old: `9007199254740992.1`, `9007199254740993`; new: `9007199254740992.2`,
  `9007199254740994`), 0.11.0 reported `COMPATIBLE` (exit 0) and 0.12.0 reports `INCOMPATIBLE`
  (exit 1). The same keys in CSV were `INCOMPATIBLE` in both versions.
- **Some JSONL numbers that were refused are now accepted.** A same-file probe containing `1e400`
  and `2e-400` was refused by 0.11.0 (exit 2) and is `COMPATIBLE` (exit 0) in 0.12.0.
- **Verdicts can move in either direction.** Keys that 0.11.0 wrongly saw as duplicates can now be
  distinct, and keys it wrongly saw as shared can now be different (counts below).
- **Numbers outside the supported bounds are still refused.** The `1e1025` JSONL probe exits 2
  with refusal code `E_INPUT_FORMAT` in both versions. In JSON output, the detail's
  `tabular_code` is now `E_UNSUPPORTED_VALUE`, naming the column, row and reason, where 0.11.0
  gave a JSON parse error. Human output for that probe is unchanged.
- **CSV type counts can change.** CSV `1e400` and `2e-400` were accepted before and still are, but
  that column is now counted as numeric.

## What was compared

Run during release preparation, comparing the published 0.11.0 Intel macOS program (checksum
verified against `SHA256SUMS`) with a local debug build of the 0.12.0 source before the version
number changed:

- 200 of 200 compatible and incompatible cases were byte-identical: all 25 old/new pairings of
  CSV, TSV, JSONL, Parquet and XLSX, in human and JSON output, with and without `--explicit`.
- 28 of 28 refusal runs (seven refusal cases in four output modes) were byte-identical.
- 11 of 11 help, description, schema and diagnostic outputs were byte-identical.
- 8 of 8 profile and lock runs were byte-identical.

These cases use ordinary values. They do not show that output is unchanged for every input.

Run after release, comparing the published 0.11.0 and 0.12.0 Intel macOS programs on randomly
generated key files (all five downloads match `SHA256SUMS`):

- 1,800 of 1,800 outputs were byte-identical: 150 ordinary CSV cases, 150 ordinary JSONL cases and
  150 high-precision CSV cases, each in four output modes.
- In 150 high-precision JSONL cases, 36 verdicts changed: 33 from `INCOMPATIBLE` to `COMPATIBLE`
  and 3 from `COMPATIBLE` to `INCOMPATIBLE`. Where 0.12.0 reported key uniqueness or overlap
  counts, an exact-arithmetic check found no wrong values. These keys are built to collide when
  rounded, so the rate says nothing about real data.
- The five probes described above gave the results described.

Linux, ARM macOS and Windows programs were not run. Release signatures were not verified.
