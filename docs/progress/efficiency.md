# Efficiency register

Base commit is b9b7ec33003e93e951a6a2c8442cb5b5a6c14a71. Numbers refer to the 72-entry Kelvin audit. The first Linux check passed with `cargo check --release --locked --workspace --all-targets`. The table below records the scope for each number. See the PR for the final integration checks.

| IDs | Decision | Comparison |
|---|---|---|
| 1, 5, 9, 18–25 | Reuse queue and tile storage, transfer expression caches together, restrict single-cell probes and filter geometry | exact paths, priorities, via and clearance decisions |
| 2, 6, 7, 10, 39–44 | Fingerprint complete symbol sources before reuse, borrow tokens, move lists and rows, share static descriptors, avoid repeated ordering | edits and reloads, ERC, malformed input, project trees |
| 3, 56–59 | Session GPU and board input reuse, region bypass, aligned PNG readback | pixels across view and project changes, unaligned crops |
| 8, 26–38 | Consume owned contours, limit temporary growth, remove repeated zone work | independent geometry oracle, cycles and equal priorities |
| 11, 12, 15, 16, 45–50 | Simplify helpers, startup and help, scan canvases once, keep Rune diagnostics, convert sweeps once | output, rendering, interactions and SPICE |
| 17 | Keep both clipping implementations. Disable only the unused truck-meshalgo VTK feature. Default analyzers, filters and tessellation stay enabled | locked graph and STEP/IGES imports |
| 51–55 | Move messages, bound the input queue, trim only retained replies | burst, EOF, cancellation, repeated tool calls and images |
| 60–66 | Borrow query inputs, isolate zone mutations, bound file reads and release ZIP payloads incrementally | file integrity, malformed archives, API replies, netlists |
| 67–69, 71–72 | Consolidate equivalent implementations | STEP, flips, pins, sorting and arc paths |
| 70 | Retain separate line style parsers. The PCB and schematic editors use different enums. Neither implements conversion from the other. | retain the default and unknown-style fallbacks |

## CM5 and resource follow-up

Linux release `82a9fe3` against `7942f65`, two logical CPUs and two Rayon workers. Seven alternating pairs per workload. Peak RSS fell in 19 of 20 and tied on version. Wall time fell in 18. BGA16 took 3.25% longer and the ten-summary session took 0.09% longer. In 24 balanced orders BGA16 took 4.92% less time. Session and flipped IC took 5.83% and 2.56% longer, within the variation of a byte-identical control. With the 24 orders also reversed, pooled medians showed BGA16, session and rendering 1.55%, 5.91% and 1.31% faster. Flipped IC was 2.82% slower with 24/48 faster pairs. A separate fresh-copy launch test used 6.87 MiB more than its control. Keep the timing and memory results separate across runs.

Four alternating CM5 pairs on the unmodified field fixture routed 25/25 instead of 22/25. KiCad with refilled zones found zero opens instead of three. All 287 other findings matched, including two courtyard overlaps and two copper-edge errors. Existing copper stayed fixed. The complete route uses 21 vias and 498.45 mm versus the designer’s 16 and 398.56 mm.

| CM5 comparison | Median wall seconds | CPU seconds | Peak MiB |
|---|---:|---:|---:|
| Failed baseline → complete | 36.17 → 38.51 | 55.38 → 56.61 | 262.87 → 288.03 |
| First complete fix `fabee72` → same copper, four new pairs | 57.77 → 45.21 | 63.92 → 58.92 | 280.70 → 261.17 |

The mixed-layer retry avoids the cut pour on the endpoint layer carrying more track. Verification and route budgets stay in place. The Linux build releases unused heap between large checks. The CLI attached to a running X11 window on a disposable lamp project. The file stayed unchanged until save and reopened with zero DRC errors or opens.

[Historical logs and review assets](https://github.com/perara/kelvin/tree/7942f652f09f1232400b645dd0fa14afd16fa14e/docs) remain recoverable. The checkout dropped 480 paths. Active manuals, tests and fixtures remain available locally.

## Existing options

4. For independent reads in a single design, use one read-only script. For example, return `Array.from({length:10}, () => kelvin.summary("R1"))` from one call. Keep review, revision, save and error boundaries intact.
13. Retain the original symbolized binaries. On Linux use `strip --strip-all -o dist/kelvin target/release/kelvin` and the same command for kelvin-app in a separate, empty distribution folder. Verify both build IDs with `readelf -n`.
14. The default checkout omits 48 historical media files (142,809,509 bytes). [Website mockups and backup](https://github.com/perara/kelvin/tree/b9b7ec33003e93e951a6a2c8442cb5b5a6c14a71/assets/brand/site-concepts), [earlier film exports and contact sheets](https://github.com/perara/kelvin/tree/b9b7ec33003e93e951a6a2c8442cb5b5a6c14a71/assets/brand/film/out), and [superseded launch screenshots](https://github.com/perara/kelvin/tree/b9b7ec33003e93e951a6a2c8442cb5b5a6c14a71/docs/launch/ready/rpcb/old) remain available in Git history. The shipped film and the media used by the site and application stay in the tree. Full clones still include past blobs.

## Follow-up

The original pull request retained two complete symbol libraries in the lamp workload. The new cache compares a BLAKE3 digest of the complete file and checks that every requested name is present before reuse. On a miss Kelvin parses the entire library, verifies inheritance and projects only the symbols in use. Tables, ERC decisions and legacy formats still reload. The cache has at most 16 paths and skips files above 12 MiB or requests above 64 distinct names per library. Those are eligibility limits, not a memory cap. On glibc Linux, Kelvin also asks the allocator to return free pages once after a cached symbol check, when all temporary source buffers have been dropped. One-shot `kelvin do` leaves this to process exit.

The router checks a candidate's known direction and turn cost before optional nonnegative penalties. Interior cells share one tile-boundary check. Costs, tie order, budgets, checks and refusal behavior stay intact.

## Earlier matched release runs

Linux x86-64 at `6bb165196542bda5cb0dc6c9addae9406c82f42c` compared with the base above. Each row measures the complete executable. Workload costs overlap. The host was shared, so small wall-time changes are uncertain. The first build at `80ab550` used 1.88% more instructions for flipped IC and failed the coordinate-limit test. The revised distance calculation passed 500,000 generated comparisons. Precomputed direction costs matched 9,437,184 cases.

Medians of seven alternating pairs on logical CPUs 8 and 10. The last two columns come from separate runs, with three pairs of user-space counters and one pair of cumulative heap profiles where available. Heap traffic differs from peak live memory. No timing threshold was applied.

| Workload | ms before → after | Faster pairs | Million instructions | MB allocated |
|---|---:|---:|---:|---:|
| version | 3.75 → 3.30 | 6/7 | 5.13 → 5.13 | — |
| guide | 17.98 → 14.60 | 7/7 | 129.62 → 112.11 | 12.21 → 7.07 |
| summary | 21.25 → 20.07 | 5/7 | 94.69 → 92.16 | 17.23 → 18.90 |
| inspect | 120.49 → 119.40 | 3/7 | 856.44 → 846.41 | 149.28 → 147.21 |
| route | 38.87 → 31.34 | 7/7 | 205.53 → 164.24 | 35.11 → 28.99 |
| save | 245.74 → 246.44 | 2/7 | 1,713.23 → 1,660.16 | 296.59 → 289.57 |
| fab | 365.94 → 340.46 | 6/7 | 867.09 → 830.00 | 159.04 → 154.10 |
| spice | 12.97 → 12.68 | 4/7 | 12.74 → 12.75 | — |
| build | 775.50 → 714.82 | 6/7 | 7,293.06 → 6,714.47 | 939.67 → 844.71 |
| 1l planar | 43.12 → 37.46 | 6/7 | 213.79 → 165.60 | — |
| bga16 | 440.93 → 412.29 | 5/7 | 4,042.34 → 3,638.80 | 372.22 → 325.07 |
| flipped ic | 2,071.60 → 1,996.97 | 4/7 | 24,014.70 → 24,114.05 | 1,179.67 → 1,085.99 |
| hv creepage | 35.15 → 29.74 | 7/7 | 191.59 → 166.74 | — |
| mixed analog | 164.35 → 143.08 | 7/7 | 1,290.96 → 1,084.71 | 179.91 → 149.23 |
| so8 powerpad | 562.24 → 413.63 | 7/7 | 5,472.09 → 5,187.95 | — |
| session | 61.65 → 52.66 | 5/7 | 387.75 → 382.70 | 49.88 → 49.35 |
| render | 322.82 → 320.31 | 4/7 | 715.04 → 710.13 | 146.91 → 143.98 |
| checks | 562.54 → 251.65 | 7/7 | 4,116.62 → 1,404.30 | 689.11 → 259.35 |
| launch | 365.45 → 367.45 | 3/7 | 1,124.38 → 1,109.79 | — |
| window | 2,621.11 → 2,715.45 | 5/7 | 2,458.16 → 2,457.25 | — |

The session runs ten summaries on a lamp. Checks run five inspections. The render session requests a board then a schematic. The full-tools interface is checked separately with repeated boards, a schematic, two crop widths and a project switch. The window smoke workload includes readback. The flipped IC still has six opens and the high-voltage case still refuses the unsafe request. An optimization must preserve these outcomes.

The unstripped `kelvin` changed from 109,129,176 to 109,132,240 bytes (+3,064). The unstripped `kelvin-app` changed from 186,980,880 to 187,299,960 bytes (+319,080). Keep those changes separate from the optional removal of debug symbols.
