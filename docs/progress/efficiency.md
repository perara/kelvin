# Efficiency register

Base commit is b9b7ec33003e93e951a6a2c8442cb5b5a6c14a71. Numbers refer to the 72-entry Kelvin audit. The first Linux check passed with `cargo check --release --locked --workspace --all-targets`. Release comparisons and regression checks are pending.

| IDs | Decision | Required comparison |
|---|---|---|
| 1, 5, 9, 18–25 | Reuse queue and tile storage, transfer expression caches together, restrict single-cell probes and filter geometry | exact paths, priorities, via and clearance decisions |
| 2, 6, 7, 10, 39–44 | Compare complete symbol sources before reuse, borrow tokens, move lists and rows, share static descriptors, avoid repeated ordering | edits and reloads, ERC, malformed input, project trees |
| 3, 56–59 | Session GPU and board input reuse, region bypass, aligned PNG readback | pixels across view and project changes, unaligned crops |
| 8, 26–38 | Consume owned contours, limit temporary growth, remove repeated zone work | independent geometry oracle, cycles and equal priorities |
| 11, 12, 15, 16, 45–50 | Simplify helpers, startup and help, scan canvases once, keep Rune diagnostics, convert sweeps once | output, rendering, interactions and SPICE |
| 17 | Keep both clipping implementations. Disable only the unused truck-meshalgo VTK feature. Default analyzers, filters and tessellation stay enabled | locked graph and STEP/IGES imports |
| 51–55 | Move messages, bound the input queue, trim only retained replies | burst, EOF, cancellation, repeated tool calls and images |
| 60–66 | Borrow query inputs, isolate zone mutations, bound file reads and release ZIP payloads incrementally | file integrity, malformed archives, API replies, netlists |
| 67–69, 71–72 | Consolidate equivalent implementations | STEP, flips, pins, sorting and arc paths |
| 70 | Retain separate line style parsers. The PCB and schematic editors use different enums. Neither implements conversion from the other. | retain the default and unknown-style fallbacks |

## Existing options

4. For independent reads in a single design, use one read-only script. For example, return `Array.from({length:10}, () => kelvin.summary("R1"))` from one call. Keep review, revision, save and error boundaries intact.
13. Retain the original symbolized binaries. On Linux use `strip --strip-all -o dist/kelvin target/release/kelvin` and the same command for kelvin-app in a separate, empty distribution folder. Verify both build IDs with `readelf -n`.
14. In a dedicated code checkout use `git sparse-checkout set --no-cone '/*' '!/assets/brand/site-concepts/'` to omit 36 optional mockups. Use a full checkout for the site and asset work. No tracked images are deleted.
