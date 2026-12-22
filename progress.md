# Progress

## 2026-12-20 · Tour and What’s New on main for 0.2.1

What’s New opens with Optimize Tracks. Compare a 15.33 mm detour with the 12.70 mm replacement. Rotation is the second interactive preview. Commands appear only where they can run. The manual and release content match the new controls. Selecting a proposed track now highlights its own segment even when a fresh draft assigns new IDs. The workspace version is unchanged.

The ad hoc signed preview at ~/kelvin-build/discovery021/agent-tour/mac/Kelvin.app includes the tour on try-021. Open the agent bar with ⌘J or the sparkle, run a local Review example, inspect the copper, then use ⌘K to preview Optimize tracks and verify the result in Checks. The first screen also offers the layout walkthrough. AI off starts on the layout path. The permanent practice action is gone. The merge includes try-021 through 943b2a4d9. The preview version override stays in its worktree. What’s New selects the 0.2.1 content when built for 0.2.1.

On the merged tree the locked workspace check for all targets and the app build passed with the approved Cargo fallback. Focused app tests passed 186, failed 0 and skipped one release timing test. The generated manual test passed 1/1. Headless Mac replays of agent-keys.json, agent-pointer.json and board-search.json each ended with 0 DRC errors, 0 warnings and 5 ignored.

Inspected intro.png, bar.png, review.png, palette.png, done.png, end.png, layout.png, routing.png, manual.png and news.png in ~/kelvin-build/discovery021/integrated/before-split. All ten matched the final integrated PNGs byte for byte. Grade A for the 960×640 keyboard and pointer walkthroughs in light and dark and the 1440×900 What’s New scene in light.

The integration check found three files over their limits. Moved the practice agent handlers to attach/practice.rs and the route helpers to tools/route/tour.rs. The file-size, dup-fn and comments checks now pass. The Run DRC button uses Kelvin’s standard weights and the route readout uses the spacing scale.

The theme check still fails with 11 grouped problems. Compared with expert/theme-main.log, integrated/theme-check.log adds frame-thread warnings for agent session locks, the synchronous tour loader path, two connectivity queries and scratch files. The interactive loader extracts the example on a worker. Connectivity results are cached per revision. No scan budgets changed. Native window restoration, draft focus, timing and full release checks remain open.

Before integration, verified 31/31 focused tests on main, 159 passed and one release timing test ignored in the agent preview and 1/1 generated manual test. Used the documented Cargo fallback after Blaze failed on ARM NEON and CGRect bindings. Headless pointer, keyboard and Search replays each finished with 0 DRC errors, 0 warnings and 5 ignored. No live agent, native window session or full release run.

Inspected ~/kelvin-build/discovery021/whats-new-list-before.png and expert/{news,review}-{1440x900,960x640}-{light,dark}.png, pkg-news.png, pkg-rotated.png, search.png and searchdone.png under ~/kelvin-build/discovery021. Review grade A. News grade A at full size and B at 960x640 for a partly visible row at the scroll edge. The theme checks still report 11 existing findings on main and 12 on try-021, down from 14 and 15. See expert/theme-main.log and expert/theme.log for attach colours, button states, spacing, angle formatting and frame-thread work.

## 2026-12-20 · Open the agent bar and review a route

The current preview is ~/kelvin-build/discovery021/agent-tour/mac/Kelvin.app on try-021. Help → Take the tour opens the board. The mapped agent shortcut (⌘J on Mac), the clickable keycaps and the highlighted sparkle all open the agent bar. Return or the arrow runs a fixed local request in Review mode. No provider or listener starts. Inspect three segments and the DRC impact, accept, open Search with ⌘K, preview Optimize tracks and rerun Checks. Layout tour remains available on the first screen. AI off starts on the schematic and hides the agent bar.

Headless Mac evidence under ~/kelvin-build/discovery021/agent-tour. Before, ⌘J left the tour on the schematic (before.png). The updated test failed on the old build because the shortcut was blocked (red.log). Now 159 passed, 0 failed, 1 release timing test ignored (tests.log). Replayed tools/motion/tour/agent-keys.json and agent-pointer.json from the packaged welcome screen. Both paths and the manual board replay ended with 0 errors and 0 warnings. Escape closed the sample and restored its cue. The layout switch, cross-probe and AI-off paths were checked separately.

Inspected intro.png, bar.png, review.png, full.png, ask.png, edits.png, optimize.png, palette.png, optimized.png, done.png, off.png and escape.png. Grade A at 960×640 and 1440×900 in light and dark. The theme check is identical to the preceding 12 findings. Ad hoc signature verified. Used the documented Cargo fallback for the ARM and CGRect failures. Native focus, restoration, timing and release integration remain open. No installer or release published.

## 2026-12-20 · Board layout and guided palette

The previous preview was ~/kelvin-build/discovery021/board-tour/mac/Kelvin.app on try-021. Help → Take the tour opens the schematic without a proposal. Search for @R1 and follow the selection to Board. Search for drc, inspect the missing connection in Checks, route between the pads and compare the old and new results. Review & optimize is optional at the start. Its palette marks Optimize tracks independently of the keyboard selection. The tour uses the actual keymap and a temporary copy. Nothing was installed or published.

Evidence in ~/kelvin-build/discovery021/board-tour. Before images old-start.png and old-panel.png show the proposal-first path and the staggered metadata column. Replayed tools/motion/tour/board-search.json, board-pointer-small.json, choose-review.json and the review scripts with the packaged app. The pointer path selected the actual finding and used Route on the pad’s context menu. The keyboard path used the tour’s route actions. Both moved from one error to zero errors, zero warnings and five ignored. Arrow-down moved the selection to Run DRC and left the copper cue on Optimize tracks.

Inspected launch.png, new-start.png, search-part.png, probe-dark.png, drc.png, found.png, selected.png, narrowmenu.png, placing.png, stale.png, pointerend.png, manual.png, agency.png, handoff.png, typed.png, hovered.png and review-small.png. Grade A for the tour and palette in the headless Mac build at 960×640 and 1440×900 in both themes. When issue detail is open, only the outline marks Run DRC so no arrow touches Delete marker.

The regression test failed with the former automatic proposal restored (red.log). 157 passed, 0 failed and one release-only timing test ignored after the fix (tests.log). The theme scan has the same 12 findings as the prior preview. Ad hoc signature verified. Used the documented Cargo fallback for the ARM and CGRect failures. Native focus, window restoration, timing and release integration remain open.


## 2026-12-20 · Guided controls and command palette

The previous preview was ~/kelvin-build/discovery021/guided/mac/Kelvin.app. Help → Take the tour starts a local proposal. A copper arrow and outline point to the review bar. The outline follows the middle segment, the eye, Search and Checks. Accepting the proposal now leads through the real command palette. Press the mapped shortcut or click its keycaps. Browse commands (>), parts (@) and nets (#), or preview Optimize tracks on R1 → D1. The schematic keeps the net highlighted and shows the key to return to Board. The finish screen shows the agent bar shortcut when available.

Headless evidence in ~/kelvin-build/discovery021/guided. Replayed tools/motion/tour/review*.json from the signed package. Verified one cue at each of seven targets and none over the palette or after the tour. Pointer, keyboard, typed Search and filter replays ended with 0 errors, 0 warnings and 5 ignored. Escape restored the Search cue. The eye worked with the list expanded. Rejection and Leave returned to Projects. The first arrow render clipped at the bottom. Corrected its anchor and checked both sizes.

Inspected pre.png, before.png, launch.png, arrow.png, edits.png, visible.png, noclose.png, batch.png, shortcut.png, panel.png, early.png, at.png, hash.png, prefix.png, cross.png, escape.png, darkkey.png, darkpanel.png, drc.png, kbd.png and leave.png. Grade A for the guided controls and palette in light and dark at 960×640 and 1440×900. 157 tests passed, 0 failed, 1 release timing test ignored (tests.log). The 12 theme findings are identical to the prior preview (theme.log). Used the existing Cargo fallback after the ARM NEON and CGRect failures. Native restoration, focus, timing and release integration remain open. No installer or release published.

## 2026-12-20 · Tour for experienced KiCad users

Take the tour now opens directly on the board with a local three-edit proposal. Inspect any segment and its DRC impact in Kelvin’s review bar. Accept, reject, compare the original copper, or undo the whole batch. Optimize Tracks works from Search and previews the change on the same net. The full DRC stays separate from the local comparison. The saved design, live agents and trust settings stay outside the temporary project. Manual routing is optional after rejection. The previous schematic walkthrough is no longer the default.

What’s New leads with the same 15.33 mm to 12.70 mm example. Rotation is a second interactive preview. The release sheet and the change that maps draft track IDs to proposed geometry are also in the main worktree. At that checkpoint the tour was still separate on try-021.

The Mac preview is ~/kelvin-build/discovery021/expert/mac/Kelvin.app. The ad hoc signature passed codesign --verify --deep --strict. No installer or release was published. Used the documented Cargo fallback after the Blaze ARM and CGRect failures. This preview uses release dependencies and an unoptimized app binary. The numbers below come from the running headless app and test binary, not a native window session.

- Reviewed launch.png from the packaged app via Search, plus review-{1440x900,960x640}-{light,dark}.png and news-{1440x900,960x640}-{light,dark}.png under ~/kelvin-build/discovery021/expert. Review grade A. Both modes keep the selected segment visible above the expanded list. News grade A at full size and B at the small scroll edge.
- Replayed tools/motion/tour/review*.json. Inspected e1.png through e9.png, last-detail.png, last-verify.png, last-end.png, keys-last.png, search.png, fromsearch.png, searchdone.png, pkg-done.png, pkg-reject.png, pkg-exit.png, pkg-news.png and pkg-rotated.png. Selecting the second edit highlights only the middle segment. Hiding the overlay reveals the unedited board. A 15.33 mm detour became 12.70 mm in two collinear segments. The first replay stalled because it assumed one segment. The guide now measures the route. Pointer, keyboard and command search reached 0 errors, 0 warnings, 5 ignored. Reject kept the existing route. Undo restored the detour, then the open net.
- The test for a proposal opened from Search initially failed on the obsolete schematic expectation. It now checks separate segment identities, zero copper before approval, exact accepted length and one undo with and without an open project. Removing the ownership fix failed the new assertion (mutation.log). Restoring it passed all 94 focused tests (tests.log). The final Search footer copy was verified in the packaged replay. Manual generation test passed 1/1.
- Theme gate unchanged from the preceding preview at 12 failures. See theme.log. The prior native restoration, draft focus and timing checks in docs/progress/021-tour.md remain open. No live external agent was used. The local example deliberately sends nothing.

## 2026-12-17 · Mac installer

The disk image now opens in Finder with Kelvin on the left and Applications on the right. The background uses the site wordmark, a copper trace and one drag instruction. Verified the 680 × 442 window with the path bar visible on macOS 27.0.1 and checked the 1× and 2× artwork. The mounted app matches the signed 0.2.0 bundle. Apple notarized the disk image. Downloaded the replacement from GitHub, verified SHA256SUMS and Gatekeeper, and compared all 16,181 files after copying the app. The release tag stayed at 4a1a8266d.

## 2026-12-17 · Website gallery

Replaced all six gallery screenshots and the routing preview with 2560 × 1600 captures from the released Kelvin 0.2.0 app. Board, Schematic, Gerber and 3D show the same PIC programmer. Footprint shows pad 1 on an SOIC-8 and Symbol shows a Virtex-7 unit. Reviewed each capture, checked the production build, ran the four site tests and verified the benchmark data. The hero, static page, preload and gallery share the same versioned Board URL.

## 2026-12-17 · Production domain

Spaceship delegates [trykelvin.app](https://trykelvin.app/) to Cloudflare. Both Cloudflare nameservers returned the Vercel project target. Vercel issued the certificate for the apex and www. The homepage returned 200 and www returned 308 to the apex. Check the canonical URL and crawl files after deployment.

## 2026-12-17 · Contributions and CI

The [contributor guide](CONTRIBUTING.md) links the bug, feature and performance forms. All three passed schema validation. The guide's test commands match [CI](.github/workflows/ci.yml). Actionlint passed locally. [All five jobs passed](https://github.com/hridaya423/kelvin/actions/runs/50163162008) on the contribution changes, including 90 engine tests, four website tests, the benchmark data check, the production site build and the Rust workspace checks on Linux, macOS and Windows. KiCad corpus comparisons and interactive checks remain separate.

## 2026-12-17 · Website agent benchmark

Published `1254f8951` to main. The Agents section at [trykelvin.app](https://trykelvin.app/#agents) now reports 56.3% fewer tokens than KiCad across [eight tasks](docs/ax/agent-tokens.md). Both tools passed all eight. The figure compares total usage including cache reads on a project-file benchmark. Four site tests passed. A deliberate one-token discrepancy failed the report check. The production section, JS, CSS and llms-full.txt match the isolated build. The linked report returned both totals. The mini passed navigation, keyboard and layout checks across 13 widths from 320 to 1440 px. Screenshots and checks are in `~/kelvin-build/tmp-tokens16/site-agents-1254f8951`. No website work remains.

## 2026-12-17 · Palette menu alignment

The signed preview now centres the chevron and aligns menus with the whole tool. All five toolbar tests passed. The [editor record](docs/progress/editor-ux.md) covers the Retina captures and click replays.

## 2026-12-17 · 3D controls and Mac trackpad

The updated `~/kelvin-build/editor17/Kelvin Preview.app` has one 3D toolbar, larger menu targets for Place and Route, quieter cancellation and Mac trackpad controls. The [editor record](docs/progress/editor-ux.md) covers gesture replays and layout measurements. All five regressions and eight source checks passed. The app suite passed 1,291 tests with 86 ignored. The 3D renderer passed 41 with two ignored. All 59 selected scenes rendered. Ten signed captures matched the tested frames. Physical trackpad feel remains unverified.

## 2026-12-17 · Chooser and alignment

The placement chooser and main tabs now share the window centre. Layer opacity labels appear only below 100%. Wheel and arrow keys reach later libraries. The [integration record](docs/progress/editor-ux.md) covers 1,288 passed tests, 86 ignored, 20 chooser renders and 16 geometry checks. A separate check caught a collapsed bus list. After the fix both bus scenes, 10 targeted tests, all eight source gates and the workspace check passed. The updated, signed `~/kelvin-build/editor17/Kelvin Preview.app` matches the verified Board and placement captures. Hardware input remains untested.

## 2026-12-17 · Editor redesign

The [editor changes](docs/plans/2026-12-14-editor-ux.md) are integrated on the existing v02 checkout. The local build is `~/kelvin-build/editor17/Kelvin Preview.app`. The [integration record](docs/progress/editor-ux.md) covers 1,286 passing app tests, 86 ignored cases, 1,577 successful renders, the subsequent small-window table fix and remaining device checks. All workspace targets passed the final check. The dedicated 10.3 GiB Cargo output directory was cleaned. The user authorized Cargo after Blaze failed to compile the ARM JPEG decoder. The installed application and original macropad project are unchanged.

## 2026-12-17 · 16:45 GMT

Finished the requested retry fixes and final blind check. See docs/audit/2026-12-16/round5/README.md for results, protocol, limitations, prior incidents and evidence. The frozen eight-pair batch 858fee049224b76676d44f3c15b6e1e54152f3ccdb42e61266fe40f5523e5153 ran once in full. Do not relaunch or use the pool again. All 16 provider receipts reconciled, the score and verification reproduced byte for byte, and all 23 pinned files matched. Both tools passed all eight strict grades. Kelvin used 1,020,715 tokens to KiCad’s 2,334,646, 56.3% fewer overall and 25.4% fewer at the paired median. Six wins and two losses, p = 0.289. Two tasks reached the 25% goal. The four tasks under 100k for both used 0.9% more with Kelvin in aggregate. The draw was random within 35 authored cases. It cannot establish a universal advantage or the effect of each fix.

All four design submissions were clean before and after independent refill. All 18 copper, outline and drill comparisons matched fresh KiCad plots. Settings hashes matched the pre-trial values after the checks. The prior Mac settings rewrite and the excluded Windows pilot’s process kill remain documented. Windows passed 4,138 tests, 148 ignored. Mac workspace check passed with warnings. The dedicated Mac build target was cleaned (26.8 GiB). The private benchmark artifacts and frozen binaries remain outside the repo.

Confirmed remote main at 299f9c2841dc552f99844772ce904d683bb593a9. All 41 website and evidence files match the working files. All three measurement tests passed and the website generator check matched. site/progress.md is local scratch. Production deployment was not checked. Website timings are from 17 December’s earlier Windows build with a quiet start. Agent code and trial records stay local on v02 per the website-only push scope. No paid work is left.

## 2026-12-17 · 16:22 GMT

All seven authors finished. The frozen plan 858fee049224b76676d44f3c15b6e1e54152f3ccdb42e61266fe40f5523e5153 passes 16 dry launches and the independent pool verification. No repeats by the specified duplicate check. There are four starts per side. All 35 tasks, including the unused 27, are retired. The authorized final paired trial started at 16:22 GMT in $HOME/kelvin-build/paired-isolated-1217/r5. Leave the plan, client, grader and product untouched during the run. The parent shell log is r5.log in the directory above the run. Do not rerun paid attempts. After completion run docs/audit/2026-12-16/sweeps/score.py, round5/verify_final.py with the frozen exclusion file and pool, and round4/quality.py with r5-bin/xtask. Report all results and keep raw inputs and transcripts private.

## 2026-12-17 · 16:05 GMT

Verified origin/main at 299f9c2841dc552f99844772ce904d683bb593a9 after adding the fixed timing order, partial 3D data and output count caveats. All 41 files from the two website commits match the checkout. No crates were pushed. The authoring pool has six reported completions, with independent review outstanding. Keep the pool sealed until all seven report. The final eight-pair protocol, executable and scorer are frozen. Use the r5-bin/kelvin binary, the earlier r4-bin/xtask for grading and r5-bin/xtask for geometry. The project check on the Mac passed with warnings. The separate website tests and all 10 static and MCP checks passed. The guarded Cargo check was followed by cargo clean of the dedicated target-tokens16 directory (26.8 GiB). All 23 frozen files still match. The live examples and timing diagnostics are recorded in docs/audit/2026-12-16/round5.

A setup author ran a version query outside the wrapper. The Mac's personal kicad_common.json has a matching write time at 15:18. I found no reliable earlier settings copy. I left it alone and stored local checksums for comparison during the trial. The prior Windows pilot interruption and this settings incident were reported to the user.

## 2026-12-17 · 15:49 GMT

The website and its measurement sources are on origin/main at aa9eeaf2419757874eade910c8f1cf5e8633ae93, checked with ls-remote. Only 41 site and evidence files were published. The v02 checkout and index stayed on 12f238116. Its local website edits match the published files. A clean export of the website commit passed the generator check, all 3 measurement tests and the production build. Mobile and desktop screenshots on the mini confirmed the speed, memory, agent and tooltip content. Mobile section links now clear the header. The timing run used Windows development snapshot 94b3c4699 and predates the final retry fixes. No further timing run requested.

Round 5 is frozen. Windows ran 4,138 tests with 0 failures and 148 ignored. On the 751 new search requests the first result was correct 408 times against 325 for Round 4. The top three contained the target 583 times against 536. The old and new executables put a write first on 28 and 17 of 168 read requests. The frozen build passed the installed design, fabrication, setup and library examples and reported 1.25 V at 2.5 V on the divider in a real ngspice run. Wait for all task authors to finish before drawing the last eight pairs under docs/audit/2026-12-16/round5/protocol.md. Finish that check and report every result. Keep all product changes local.

## 2026-12-17 · 15:37 GMT

Scope update at 15:34 GMT. Wrap up this round, run a final test, and push the website only to origin/main. No more development sweeps or new speed campaigns. Use the 17 December quiet run at 94b3c4699 for published figures. Site generated and built, 3 tests passed. Windows d0c41a7dd passed 4,138 tests with 148 ignored after the solid zone input fix. All 11 new skill links resolved, the linked lamp example routed, saved and delivered in one call, and CLI and MCP passed fabrication preflight. Mac workspace checked, AX 281 and plugins 439 passed (one ignored each), static gates and agent text passed. Final comparison reduced before the draw to the standard eight pairs and no previous-build arm. Authorship still in progress. No case content inspected. Retain all successes and failures.

## 2026-12-17 · 15:19 GMT

Windows snapshot fc4a5c80d700b28cbac613a4df5c6e55d312c3a4 in effproof17an passed 4,137 tests across engine, CLI, AX, API and plugins. Zero failures, 148 ignored, user settings unchanged. The Mac CLI confirmed build with delivery in one call, fab preflight passed and standalone checked setup saved. The next trial has seven independent authors on 5 cases each. Keep the cases private and uninspected. Pin the current build and prior control before the random draw. The 751 discovery requests are sealed separately. Finish checking the first-call guide, current perf build and balanced Windows timings before refreshing the site.

## 2026-12-17 · 15:09 GMT

Debug through 15:07 UTC. New blinded search set outside checkout at $HOME/kelvin-build/paired-isolated-1217/discovery5/sealed.tsv SHA 4906e706c88ed7572c2021fbdd0c78cd9df53ec6045b8196f68e40501136e27e. Seven Sonnet authors plus one replacement for one empty row, IDs joined, all 751 distinct, no answer names with dots, no exact dev repeats, no content viewed. Freeze build before scoring via round5/discovery.py. Search direction tests 16 AX and 30 engine green. kelvin.inspect({refill:true,layout:true}) returns part locations and pad nets. Six tests passed including two red before. All placement rows and net mappings agreed with separate queries on 4 retired R4 boards, DRC and ERC summaries unchanged, see round5/layout.json. Reproduced false persisted for changed build values, package and invalid fields. Fixed in build.js. Repeat and 4 conflict live probes now right, both repair paths via explicit symbol edits saved on both documents with zero DRC and ERC errors. Plugins tests_build 63 passed. Working on invalid objects becoming [object Object], then guide/access/first-call improvements. Latest paid result remains R4. No claims against unseen tasks until next frozen trial.

## 2026-12-17 · 14:50 GMT

Perf fab2d280. Dev placement with checked retry 12/12 clean KiCad, thermal 25/25, searchable engine intents top three 538/677 vs 478/677. Warm paired search p50 0.81 ms vs 4.53 ms. Verified both structured sim paths on live ngspice. Reproduced a dead end single-layer suggestion and stale pass totals in scripts with post-route copper, fixed both and observed the new responses on debug. Next improve initial discovery and review evidence, freeze another independent pool before comparisons and run four balanced Windows timing passes. No public deployment.

## 2026-12-17 · 14:33 GMT

A 23-part 42 × 34 mm development board that failed on thermals and stranded silk labels now saves in one call on the debug build. All 63 connections routed. KiCad 10.0.7 found no DRC or ERC errors, warnings, opens or parity differences. The router tried a shorter via cost inside the time budget. The silk pass gave blocked labels and their neighbors priority. All 16 silk tests and the swapped and shifted finding controls passed. The perf rebuild is running. Rerun the open placement and thermal suites, search measurements and Windows tests before freezing a candidate. The paid 28-pair R4 report in docs/audit/2026-12-16/round4/README.md predates these changes.

## 2026-12-17 · 14:11 GMT

Current Mac tree passed cargo check --locked --workspace --all-targets. AX 280, plugins 433, CLI 137 passed, 9 ignored across the three. The tool description now adds 14 bytes. The agent-text hash check caught that change. Record a new baseline after the text settles. Linked review evidence preserved all DRC and ERC rule groups and the review rows on four retired inputs. JSON simulation, hole lookup and Gerber identity are integrated. Freed 25 GiB of owned Cargo incremental data. Next check thermal recovery, run fresh paired evidence and time the pinned build on the quiet PC with balanced order. Keep the retired draws private.

## 2026-12-17 · 13:52 GMT

The 12:22 quiet Windows speed pass finished. Its 106 paired process medians favor Kelvin, with two unmatched KiCad exports. The median ratio is 9.33 across process rows. The 45 matched copper, outline and drill comparisons over nine submitted designs passed. The checker rejected each of three altered packages. A component value prefix explains one double failure. Scores remain frozen. The other failed Kelvin design exposed a real omitted branch. A generic missing component now blocks finish and a repeat build no longer marks old wired pins unconnected. The failed-attempt checkpoint leak and discovery fixes passed live checks and targeted suites. The new bare-board flag passed 14 CLI, 6 documentation and 40 plugin tests. Next integrate the four remaining improvements to fabrication, holes, tool guidance and simulation. Rerun the integrated gates and a new blind evaluation, then use the order-balanced four-run speed pass for the site. The frozen runner source and private receipts remain under ~/kelvin-build/paired-isolated-1217. Never repeat a paid case as fresh evidence.

## 2026-12-17 · 13:31 GMT

The 17 Dec blind comparison finished at 13:27 UTC. Evidence lives in docs/audit/2026-12-16/round4. All 70 metered attempts match the locked draw, with no repeats or missing usage. The first launcher stopped after three completed attempts on a missing reference plan path. The continuation validated that prefix, then ran the remaining 67. Kelvin passed 26/28 and KiCad 27/28. On the 26 strict pairs Kelvin used 3,364,219 vs 4,603,268 total tokens, 189 vs 167 model responses, 720.6 vs 1,876.2 seconds. Fourteen wins, twelve losses, one at or below a quarter, two-sided sign p = .845. Against 13 Dec Kelvin, each passed 13/14 and 12 matched. Retire all 35 cases. Keep the original evidence frozen. Check independent Gerber and drill equivalence, diagnose design and costly agent paths, test the discovery and checkpoint changes, then take a new balanced Windows timing run after changes. The 12:22 Windows pass is still in progress. The working tree remains shared and uncommitted.

## 2026-12-17 · 13:11 GMT

Both frozen runs continue. Blind Sonnet trial recorded 36 of 70 attempts with the first three preserved by the prefix check. Windows entered the quiet benchmark with 4.45% mean CPU and 9.41% peak. Do not open cases or compare arms until all attempts finish. The next search patch is separate from both runs. The 328 development prompts reached 182 first hits and 270 top-three hits in the extracted Rust ranker, up from 149 and 238. Two posting lists reproduced all 582 top-five results of the previous ranker at about one fifth of the CPU cost in that harness. These are development measurements. Session search recipes replayed against the pinned CLI on scratch boards. The new checkpoint receipt, negative instructions and Rust tests still need a build and live verification. See docs/audit/2026-12-16/round4/protocol.md for the frozen evaluation.

## 2026-12-17 · 12:47 GMT

The two trials continue. As of 12:47 GMT the sealed agent comparison has recorded 25 attempts and started number 26 of 70. No interim scores or case contents opened. The Windows tests for the frozen code passed 4,073, failed 0, ignored 147 across 35 suites. The Windows speed run started at 12:22 after an idle check and is still in progress. Separate development work after the freeze fixes stale argument ranking, normalizes built-in search phrases and recognizes reference lists. A stand-alone Rust check now re-ranks custom.alpha to custom.beta when the matching argument moves. On a private copy of ecc83 the frozen CLI returned the expected 2 parts, 4 pads, 4 pins and 2 symbols for the suggested two-reference calls. Full integration checks on new discovery code wait for benchmark machines to be free. Keep the locked files unchanged until the draw and verification are complete.

## 2026-12-17 · 12:22 GMT

All seven independent authors finished. Locked plan c5191203608688d2719a49ccf11beb4364daa7770254520bf313af23b2c8f919 covers 28 pairs and 14 earlier-version controls. All 70 dry checks matched. Three attempts were recorded before the launcher looked for a copy of the plan in reference/ and stopped. The copy has the same SHA. The separate round4/continue_draw.py refused when asked to skip two, verified three, and continues only the 67 unstarted assignments with the original pinned functions and schedule. Session 88103 writes operational counts to paired-isolated-1217/r4-continue.log. No new draw, retry or reading interim results. Check r4-protocol.sha256 and r4-continuation.sha256 before scoring. Windows effproof17al passed 4,073 with 0 failures and 147 ignored. Machine timings run on PC session 69730, effproof17am, snapshot 94b3c46996627f2d0e1fccbaeac9e7ec19100a73, crates tree e01961c77a637b535d30550519f56d32924c2d31, output D:/kelvin/bench-runs/timing-r4-1217. CPU 30-second mean 4.45%, peak 9.41% before the full suite at 12:22 UTC. No PC builds or other benchmarks while that runs. Next verify site figures, grade the completed draw, and run the supplemental geometry check on all designs.

## 2026-12-17 · 12:12 GMT

The new comparison build was frozen at 12:12:16 UTC before any access to the evaluation pool. See docs/audit/2026-12-16/round4/frozen.json and protocol.md. The two Kelvin perf builds start with SHA-256 2bcfbf6b and a6be53d6, the grader d6fbf913. The locked files are in paired-isolated-1217/r4-bin and r4-protocol.sha256. Six authors reported completion, review still outstanding. No new paid launches yet. On 677 existing development requests the earlier build got 143 top-three hits and the new one 478. This is an in-development check. A secondary geometric comparison will use private copies of all designs without changing grades. The first full PC test caught an unsafe runnable revision example and two stale help contracts. Feeding the preview example to the latest build now leaves the revision and title intact. All 24 related Mac engine tests passed. effproof17al is running a full Windows rerun. All nine source checks and the MCP text budget passed. Never read the pool, answers or private attempts during an experiment. Use the locked verifier to check identifiers, balance and hash equality.

## 2026-12-17 · 12:01 GMT

Windows test snapshot effproof17ak and a Mac performance build are running. Five authors reported complete. No new benchmark cases inspected, drawn or run. The Windows comparison on stripped interf_u reused 39 of 176 refill checks, rechecked the whole board, and ended with 37 connections open on both versions. The new prefix-cache test failed with the old code and passes after the fix. The real MCP revision-only edit now retains SERIAL PIC PROGRAMMER. Board title edits patch only provided fields, replace:true explicitly replaces the block, and IPC still replaces the entire block. One API, nine engine and 84 selected plugin tests passed, then all 14 silk tests and 15 result-navigation probes passed. An opt-in quarter turn fits the narrow board where a fixed-angle reference stayed on a pad. The direct part example created a linked one-pad pair in preview with no writes. The static checks pass after removing the redundant KiCad path from the audit harness. Re-pin the startup text against the next perf binary. Protocol, grading and timing limits remain unchanged.

## 2026-12-17 · 11:45 GMT

The fresh blind comparison has a prespecified protocol in docs/audit/2026-12-16/round4/protocol.md. Seven independent authors have separate private pools. No draw or launch yet. The launcher balances first position per workflow and adds a December 13 reference build on two cases per workflow. The exclusion inventory covers 160 jobs and 102 reserved cases. Prior runners remain pinned under paired-isolated-1217/runner-before-balanced. A rerun on Windows with the corrected search deadline and the original retry policy left 37 opens on stripped interf_u. The rejected 2× scheduling threshold left 45. A test caught the repeated refill of an identical copper prefix, two refills instead of one. The fix reuses only identical prefixes, still locates a changed track under its old ID and always rechecks the board. Mac placement tests and a PC comparison are running. Keep the compact board failure visible. Never use the development placements as held-out results.

## 2026-12-17 · 11:24 GMT

The Mac CLI reads all 28 setup pages in one call. All 22 extra pages matched raw engine replies and 25 setup and reference tests passed, including a refused mixed write that kept the title. Sixteen paid pairs are still frozen at the earlier build. Experimental layouts in the isolated layout-lab shorten tracks but one compact MCU layout still fails thermals. Testing a guarded draft and a router correction for inner versus outer job time limits, including effproof17ah on Windows. The previous time estimate experiment did not close any more connections on stripped interf_u. No fresh speed or token claims from these experiments.

## 2026-12-17 · 11:03 GMT

Mac CLI 64c92cf5 and xtask a7fec2db are built. The live nested-review probe now passes 15/15 steps, up from 4. Two new negative tests caught phantom library registration and retained files after a returned build failure. Both pass with rollback in place, 32 targeted cases green. The guide created Header3, preview and injected failure wrote nothing, and KiCad produced a symbol SVG and footprint SVG. Three real CLI parts check tests pass. Experimental passive relocation on 12 development specs cut trace length from 3952.7 to 2947.7 mm, vias 159 to 113, but first saves fell 11 to 10, so it remains in scratch only. The Windows large-board replay ended at 27 opens after 675 s. Ground-first plus shove left 29 opens and two thermal errors. Next test verified placement alternatives and profile routing. The skill text hash is pending once guides settle.

## 2026-12-17 · 10:50 GMT

The 16-pair independent trial is frozen. Both programs passed 12 complete pairs, with 43.6% fewer tokens in aggregate for Kelvin and wins on 7/12. Later work is development only. The file validator now reproduces the failed library submission’s F.CrdYd typo and a silk-to-mask defect on another part. Named registration passes 16 engine and 22 plugin tests. Next verify selectors, graphics, file checks, rollback, larger design and routing work. The Windows development route trial uses effproof17ac. Keep the older and newer trial evidence separate.

## 2026-12-17 · 10:33 GMT

All 32 Sonnet 5.5 trials finished. The original scores and limitations are in docs/audit/2026-12-16/sweeps/README.md under Independently authored comparison. Strict 15/16 vs 13/16, 30 complete receipts. On 12 strict passes in both arms, 43.6% fewer tokens in aggregate, 7 wins, 2 at the quarter target. Runs 02 and 16 timed out for KiCad and cost Kelvin 82.6% of its tokens. Code tested against these cases from now on is development work. Do not overwrite the frozen evidence.

Windows effproof17aa passed 70 route, 15 AX and 38 plugin tests. Next verify the negative control on the stale-fill connection, finish the Windows routing timing comparison against 18dea441, investigate the library load failure independently of the grader and fix expensive agent retries.

## 2026-12-17 · 10:26 GMT

The 69 active Windows routing tests passed after correcting a duplicate ID in the new test. Four stayed ignored. On the next snapshot 9 AX and 21 plugin tests passed, including a real reproduction with an unfilled GND pour. The old binary reported success for --require-complete while the board still had a requested net open. CLI now reports net_opens separately from board_opens and preserves the file. A routing plan no longer prints a completion count. Page and count filters in board.ratsnest and the JavaScript and Python board.opens helpers are in progress.

On the stripped interf_u development demo, a two-call ground-first run left 29 opens, ground last left 30, and disabling plane_cost left 43. All remain behind 24 on the earlier build. The ground-first profile recorded 131 seconds of graph search and 27 seconds in fills. Added an early cost check for paths that cannot beat a cell's existing distance. Still to measure, including geometry equality. The independent trial is still running.

## 2026-12-17 · 10:13 GMT

Windows 1d58cf13 passed 4 API, 9 discovery and 3 checked-save tests. The real kipy client in tools/ax/checked_save.py verified a held open commit, an ordinary save after EndCommit, blocked shorts, stale poured copper and mismatched rules, and an exact approval with a refill. No KiCad settings change. Of 69 active router tests, 68 passed and one new test had a duplicate fixture ID. Fixed the ID for a rerun. Four ignored.

The stripped interf_u rerun on 7901bae7 planned all 164 fresh connections, but left 37 actual opens against the previous 24, a regression. The run timed out of the retry stage. Investigating plane splits and starving thermals. Changed the plan-only digest to stop claiming zero opens, added selected-net counts and exposed --retry on the CLI. Verification pending. The independent paired trial continues with frozen builds.

## 2026-12-17 · 09:59 GMT

The 800 s Windows retry on stripped interf_u still left 24 actual opens. On 594f6a24 the same-layer pour case planned zero connections. On 68f60eb2 all four fresh tests and 63 more routing and repair tests passed with 4 ignored. Retry now plans from a fresh private refill and can pair an open pad with a direct pad or via contact on that island. Incomplete refills cannot replace checked routes. Windows perf 7901bae7 is building for the same 240 s demo probe.

The same Windows debug snapshot passed 4 API, 9 IPC doc and 3 gate tests. A real kipy client verified the open-commit veto, saving after EndCommit, refusal of a short and exact settings review. A stale pour correctly held the approved save too. An explicit zone.fill_dirty call cleared the hold. Added opt-in refill=True for already filled stale pours only and extended tools/ax/checked_save.py. Rebuild and test that integration. The paid isolated comparison has started all 32 trials. Keep the records sealed through completion.

## 2026-12-17 · 09:43 GMT

On the Windows demo pic_programmer at snapshot 25dab28b the new shared Python and JavaScript kelvin.connections host accepts reference and net arrays. A four-part lookup took 50.5 ms and 497 B against 185.4 ms and 883 B over four separate lookups (same debug binary, 5 samples). An optional max_ends returns requested pins first and names the omitted count. These are local probes. The independent paid pairs still run in isolation with locked inputs and binaries. No grading or scores yet.

A real kipy client loaded 63 parts but had no checked-save binding. A raw KelvinCheckedSave also wrote staged title information while our own IPC commit remained open. Added pcbnew.KelvinCheckedSave(board), exact rule-list comparison, structured holds and an open-commit guard. Windows build and live kipy run of tools/ax/checked_save.py still due. The original SaveDocument and SetTextVariables keep the KiCad semantics. Never use the raw paid harness.

On Windows perf 04d4520e a development route on stripped interf_u in 240 s routed 142 of 162 but left 24 actual opens. Retry with a longer window is running. The original plan skips seven pad to zone edges. A fresh zone.fill in scratch before the plan gives 160 attempts and 4 skipped GND connections. Investigating same-layer zone connections. Tests in route_inputs_tests.rs need a negative run before the change.

## 2026-12-17 · 09:14 GMT

Attached setup uses the usual app review and checked save. Windows snapshot 740932d6 passed 122 tests (3 ignored). On the public pic_programmer fault injection, the initial moved-pad change did not reconnect a junction. The junction fixture failed on d44efbcc. A controlled net-only route showed that new copper needed room around an obstacle. On 6973de2e moved plus retry reconnects R2 to /VPP_ON with zero new DRC errors and leaves /DATA-RB7 open. The 18 repair tests also cover undo. Seven installer tests and the joint part-picture and board-look MCP test passed. The prior binary replaced private types on a second install and dropped the second picture. Both tests failed on cfb0803b.

The 16-pair paid plan is still running. One trial hit the 1800 s limit. The expired sandbox's residual shell and children were stopped after identity checks. No test answers have been opened. Keep every run and use the frozen scorer and audit first. A separate audit_limits.py checks any missing provider receipt against its actual emitted turns, with a distinct paired subset for complete receipts. It reproduces all 16 previous complete receipts exactly and refuses nine corrupt partial records.

## 2026-12-17 · 08:56 GMT

Windows workspace check passed on ddea453b, then 39 CLI tests passed. A wider run caught a bad simulation example and four fixtures smaller than the new 1 MiB result limit. Fixed the example and tested adjacent byte counts at the limit. Windows cc723743 passed all 830 CLI, AX and plugin tests (15 ignored). Windows fb3c0071 passed 3,312 engine, API and AX tests (132 ignored). The two runs overlap on AX. Fresh skill installs now include the index and topic files, while pre-existing declarations and combined workflows still refresh. Scripted board setup keeps exact constraint results inline and omits internal source lines from bad-argument errors. No user settings changed. The next snapshot adds attached setup as a normal reviewed script, with no local automatic approval. For moved parts, the original R2 probe exposed a remote dangling end and a zero-connection repair. The local plus retry change passed 18 targeted tests. Verify it with the full public demo and check KiCad. The paid independent trial remains in progress. No trial content or results have been inspected.

## 2026-12-17 · 08:38 GMT

The independently authored 16-pair trial started at 08:34 GMT. Both dry runs of all 32 launches matched. Do not inspect the inputs or results until the whole batch ends. The protocol is docs/audit/2026-12-16/round3/independent-protocol.md and the scratch root is ~/kelvin-build/paired-isolated-1217/r3. The PC is checking snapshot effproof17. The later changes to review, retry ordering and shell query pagination are outside this trial. Two negative mutation controls failed as intended. After restoring the code, 25 router tests and four inspection tests passed.

## 2026-12-17 · 08:25 GMT

Preserved the 08:10 Mac perf build as ~/kelvin-build/paired-isolated-1217/r3-bin/{kelvin,xtask} (SHA-256 c57fec68957895e2… and e3ef5297161e41e7…). These binaries predate a challenge author’s completion message that mentioned some task details at 08:11:48. Use those binaries for the independent comparison. No raw tasks read. Exclusion manifest r3-excluded.json covers 128 prior jobs and 84 reserved specs. Awaiting the final independent inputs. Reconciled both earlier frozen batches with round3/audit_pairs.py, including published totals. Seven score tampering controls were all detected.

The mid-size design passed in one call with both pin naming styles. All 15 outputs were delivered and KiCad DRC, ERC, parity and unconnected counts were zero. On that frozen build a stripped public demo still routed 85/86. The remaining open nets changed between first pass and partial repair. A bounded alternative ordering that also considers earlier refusals subsequently routed 86/86 on the same input in one call, saved and passed KiCad with no issues. No checks relaxed. Probing the timing and safeguards. 126 focused tests passed, then four inspection tests. Review on a 204-symbol board kept all 16 DRC and 11 ERC rule counts after the example budget fix, up from just eight DRC groups. The 451,010-byte evidence snapshot stayed accessible. Current debug and perf changes after 08:10 must remain separate from the frozen run.

## 2026-12-17 · 08:11 GMT

Reconciled both isolated Mac batches (32 original provider transcripts) with docs/audit/2026-12-16/round3/audit_pairs.py. All provider token categories, tool counts, response counts, reported list costs and stored grades match. The confirmation run had 6/8 strict token wins, a descriptive two-sided sign test p=0.289. No population-level claim. Preserved binaries in ~/kelvin-build/paired-isolated-1217/confirmed-bin. The second batch uses new seeds and answers from familiar task generators. Keep the independent author pool sealed until the entire next experiment finishes.

Third pass, compiled 13 focused AX tests, 78 plugin tests (1 ignored), 9 CLI one-shot tests and 21 routing ladder tests green. Reproduced a 5 mm leak from a failed build and saw the edit roll back on the rebuilt CLI. Both CLI and MCP now refuse ambiguous simulations. Real ngspice confirmed an explicit 1 kHz cutoff. Newer changes include structured snapshot reads, sampled violation identities, targeted hints first, port parsing, keeping user fields in kelvin do and failing a rejected preview. Retest these edits. Test work is on Mac under ~/kelvin-build/tmp-tokens16. Check r3-{pic,design}.log, then run the full build and gates. Paid runs must use the macOS isolated paired.py launcher. Do not run on the shared Windows account.

## 2026-12-17 · 07:49 GMT

The second isolated comparison (71608a1d754f) matches all 16 original modelUsage totals. Both tools passed all eight strict checks. Kelvin used 2,548,352 tokens vs KiCad's 6,623,400 and lost on fabcheck and sim. All eight grading specifications and seeds were fresh against 128 + 76 earlier records, but the starter board repeats. Setup always generated pic_programmer. Treat this as a generator result. No deployment. The quiet speed run on snapshot 8a74c5861 is in docs/speed/scoreboard.md. See docs/audit/2026-12-16/sweeps/README.md for the stopped Windows pilot and isolation.

Third independent audits are in docs/audit/2026-12-16/round3/. On the 204-symbol project, a 448,991-byte snapshot is now selectable and the two followups took 42 ms combined. New optional preferred placement has nine tests. A collision mutant failed five, then all 45 build and inspect tests passed. Sonnet calibration with a fixed call measured 3979 first-response input tokens for 5 common tools, 6102 with the four additional Kelvin tools, 5691 without the Kelvin instructions. Next integrate third-pass fixes, guard the review baseline, and draw two nonoverlapping eight-pair sets from independent sealed examples. Keep ~/kelvin-build/paired-isolated-1217/independent private. Do not open task content until each frozen run ends. Use only guarded tools/ax/paired.py on Mac. Do not run paid workers directly under the same user on PC. Build via authorized Cargo with CARGO_TARGET_DIR=$HOME/kelvin-build/target-tokens16. Recheck timing on a quiet Windows host only.

## 2026-12-17 · 07:31 GMT

Completed both arms of plan 71608a1d754f, eight pairs on macOS. Both passed 8/8 strict with no regrade. Kelvin 2,548,352 tokens vs KiCad 6,623,400, 90 vs 131 responses, 94 vs 126 calls, 7 vs 13 errors, $1.4612 vs $3.6599 and 487.8 vs 1578.4 seconds. Median pair ratio 0.6785. Six token wins, two quarter-target wins. Fab check and simulation still lost. The score is frozen in docs/audit/2026-12-16/sweeps/isolated-confirm.json. Added named placement collisions and rule-focused review plus trailing words in guide lookup. Saw all three fail before fixes, then pass. Third independent Opus and Neon audits underway on the frozen build. Sonnet working on optional soft placement targets. Next verify the integrated build and new source hash.

## 2026-12-17 · 04:19 GMT

The second isolated eight-pair Sonnet 5.5 comparison is running in ~/kelvin-build/paired-isolated-1217/confirm. Plan 71608a1d754f with 128 earlier job records and 76 sealed cases excluded. Do not restart. Its performance binary passed the agent-text gate. Workspace check passed. CLI, AX and plugin suites passed 764 tests with 15 ignored. All nine local source gates passed.

## 2026-12-17 · 04:12 GMT

The setup replay now passes the grader on a fresh copy. GND and VCC stayed assigned after POWER became Power. An engine test first reproduced the lost 0.275 mm via gap, then all 54 engine setup tests passed. The linked library pair saved with both files written. Updated the guide and pinned the agent text at 3,790 + 881 bytes. Building a perf binary for a second isolated eight-pair run. Its exclusion file includes the first eight pairs. Do not start the older Windows launcher.

## 2026-12-17 · 04:03 GMT

Isolated comparison complete. Original strict grades 7/8 each, 8/8 each after checking all 16 unchanged copies with a fix for the module catalogue's exact source ID. See docs/audit/2026-12-16/sweeps/isolated-eight.json and isolated-regrade.json. Kelvin 2,890,625 tokens vs 4,066,301 (29% less), $1.5052 vs $3.0555, 499.3s vs 1510.5s. Median ratio 1.37, only route reached 25%. Setup was worst. New guide lookup and project-stem handling passed the real suites. Working on preserving net patterns explicitly, then rerun the build, gates and setup workflow.

## 2026-12-17 · 03:20 GMT

Mac isolated pilot 807e109b0a3d started under ~/kelvin-build/paired-isolated-1217/pilot. Do not restart or inspect tasks. The guarded controller excludes 128 earlier job records, 68 sealed specs and the calibration job. All 16 dry runs and repeat checks passed. Sonnet 5.5 received only sandboxed MCP tools on both sides in two independent $0.04 total calibrations. Both read 63 footprints, DRC zero. KiCad 10.0.7 ERC clean and Python worked. Kelvin rendered a 480 px board. Process, path, link and socket controls passed. The Mac setup differs from the Windows pilot. Report it separately. See tools/ax/paired*. Benchmark tests 34 passed, four ignored.

## 2026-12-17 · 03:10 GMT

Stopped fair-eight-1217 during the first KiCad route. The agent ran taskkill by image name against python.exe on the shared PC. The controller died and unrelated Python processes might have been terminated. Stopped the remaining identified benchmark processes and verified KiCad settings unchanged. Evidence is in the private paired-zp81o69s transcript on the PC. No result. Do not resume this plan or run uncontained paid workers. Investigating OS isolation and independent controls.

## 2026-12-17 · 02:57 GMT

Windows timing-clean-1217 finished with 138 comparable rows of 140, 106 whole processes, median 9.6×. Both sides have matching shared work counts on those rows. Three memory pairs gave 236.2 and 586.4 MiB. Site generated locally, 3 tests passed, build succeeded and Mac mini screenshots reviewed. No deployment. Sonnet 5.5 eight paired cases started at 02:56 GMT on 1a9d1c0b3915fea82b691908090b7a95317f0d9d in D:/kelvin/bench-runs/fair-eight-1217 using old-record and sealed exclusions, plan 6242c293620715a8046f0acc3b020c1ca8794c0214f589b526df9f00fe192931. All 16 dry launches matched, both stock tables pinned. Keep private transcripts out of the repo. Compare all cases, including failures.

## 2026-12-17 · 02:03 GMT

All 69 selected extended engine tests and all 14 extra CLI and plugin tests passed. All-target workspace check, nine source gates, agent text and git diff --check passed again. See docs/audit/2026-12-16/sweeps/README.md. Windows speed and idle run in progress. Follow with the fresh eight pairs and website generation. Do not use the older draft numbers.

## 2026-12-17 · 01:44 GMT

The Windows rerun on snapshot 8a74c58619f38c99e6db89773ac5205bbe7b1d06 owns seat-router. CPU over the 30 seconds before the run averaged 2.85% and peaked at 9.63%. See D:/kelvin/bench-runs/timing-clean-1217. Collect speed, idle and tool counts before starting any other Windows work. Only timing-clean-1217 may feed the site if the checks pass. The older timing and interrupted pilot had incompatible library configurations.

Mac cargo check --workspace --all-targets passed. The engine went from seven failures to 2,998 passed with 128 ignored. A pure net rename no longer produces an extra footprint data change. The tests inject their own DRC and ERC violations instead of relying on missing stock libraries. Platform path tests no longer race the global protected settings switch. The API, AX, CLI and plugin crates passed 826 tests with 16 ignored. Benchmark harness tests passed 56 with four ignored. Run the eligible ignored tests and repeat the paid comparison with the pinned tables.

## 2026-12-17 · 01:27 GMT

Reject timing-1217 for publication. On pic_programmer an empty KiCad config added 41 footprint and 44 link warnings. Matching stock tables gave zero on both sides. The new timing and paired runners install the same tables in private folders. Verify on Windows, then repeat the quiet speed and memory run and use only fresh matched pairs. Plan 561178196f32 started with the older configuration. Keep it exploratory and exclude its draws from future runs.

The Mac passed 796 API, AX, CLI and plugin tests, 170 focused engine tests and 56 attach tests. Ten, two and two were ignored respectively. A failed build now blocks a save even if a script discards the result. The corrected retry delivered 15 files and passed checks in a new process. On the stripped interf_u board the two old runs connected 126 and 124 of 162 in about 243 s. The two new runs connected 142 in about 114 s. Twenty-four opens remain. See docs/audit/2026-12-16/sweeps.

## 2026-12-17 · 00:38 GMT

All four default design probes and their four solid-pad controls saved and passed KiCad with zero errors, warnings, opens or parity differences. Three designs require one review of the mounting holes. The four bad-input variants all stayed unsaved. See docs/audit/2026-12-16/sweeps/design-1217.json. The Mac ran 795 API, AX, CLI and plugin tests with ten ignored, 155 engine tests with two ignored, and nine source gates. A later routing experiment is still under test. The 162-connection case stopped at 125 in 240 seconds. Do not run a second job on Windows while the timing and memory sampler own it. The next sealed comparison and site update follow that run.

## 2026-12-17 · Agent verification

The quiet Windows timing run started at 23:45 on revision 634a5e7c9. No other job may use that PC until timing and idle memory finish. The three Mac mini traces gave 0.515 ms median and 144.1 ms at the 95th percentile. Keep both in the site copy. Access tests on the Mac passed 146 engine checks and 56 attached checks with two ignored in each group. All nine source checks passed. The broader API, AX, CLI and plugin run found six failures. Targeted reruns passed after fixing stale pours in stitch and update, the port-specific path fixture and three replays affected by automatic refill. Resolve now shows package provenance and local keepout bounds. A missing footprint render points to the symbol's actual package when available. Recheck the full group and workflow probes, then run a new sealed trial after the speed run and refresh site figures.

## 2026-12-16 · Overnight efficiency sweep

[Scope and proof sequence](docs/audit/2026-12-16/sweeps/README.md). The first Mac fixes distinguish a no-op from a previous undo step, preserve the board title and report Git reads correctly. The overnight pass adds checked routing, saves and export composition. On the Mac, 56 attached tests passed and two were skipped. The PIC replay closed all 86 connections with zero DRC errors. Windows snapshot `d6ae7c753` passed the agent text gate and 16 dry launches. Paired Sonnet 5.5 trial `fb95a7370ae2` finished at eight strict passes per tool. Kelvin used 10,560,097 tokens and $3.9147 against 2,838,691 tokens and $2.6357. Both design cases needed extensive cleanup. On the second Mac pass, the PIC script and the save gate both report one real error after moving R1. Failed fills now block saving. Incremental builds kept two power flags without duplicating them. Search returned the intended operation in the first three results for 478 of 677 development requests, up from 427. The second Neon and Opus reviews are in. The Mac CLI reproduced four false successful saves on specification and placement failures. All four now return build_failed with persisted false. Exact, changed and stale approvals pass with a checkpoint. Third pass on Mac: the guide example delivered 15 files in two calls and reopened cleanly. Broken profiles, reload identity, unchanged moves and the review net index have real regressions and passing controls. Windows timing is underway on snapshot 634a5e7c9, with no paired agents on the PC. Further integration checks, a fresh sealed comparison and the site refresh are pending. The user approved Cargo on Windows and Mac and paid paired trials. Keep the shared v02 changes intact.

## 2026-12-16 · Agent workflows and repeated work

[Proof and next checks](docs/audit/2026-12-16/journeys.md). Gemini 4 Neon and Opus 5.5 traced agent workflows on the shared v02 tree. The Mac CLI now handles grouped label alternatives, pours, routing summaries, power symbols and library previews. Search can return executable export plans. A real scratch run created all 11 supported export formats. The plugin runner now checks design saves by default. The short-circuit regression failed before the change and passed after it. No new paid run or merge. Keep rule approvals bound to the reviewed revision. Check Windows, the attached app and model response counts separately.

The final Mac build passed 259 focused tests, the 29-call replay and 27/27 targeted checks. The lamp project took five calls through checked delivery, down from six. With the current guide it returned 9,151 bytes and clean DRC and ERC. On known wording, script search reached 74/74 in the first three. Engine search stayed at 427/677 with four gains and four losses. There is no new model token measurement.

## 2026-12-16 · Agent token use

Neon and Opus traced the last pilot’s token deficit to repeated context on extra turns. The field logger contributed 96% of the gap. [Changes, evidence and remaining work](docs/audit/2026-12-16/token-results.md). The Mac Cargo fallback built the current CLI and xtask. All 202 focused tests passed, as did the agent-text, comments, file-size and whitespace checks. In a paired offline replay, five edit replies shrank from 6,190 to 4,935 bytes after path normalization. The updated CLI recovered a standalone board without touching its sibling and blocked an old rule approval. Windows candidate validation, attached-session verification and end-to-end token use remain open. No new paid run or merge.

## 2026-12-16 · Four fresh Sonnet 5.5 pairs

Both tools passed 4/4 on setup, library creation, design and routing. Kelvin took 923.2 agent seconds against KiCad's 1,846.8, used 5,017,867 tokens against 2,472,572 and cost $1.8017 against $1.8132. Board design accounted for 96% of the token gap. The locked plan and independent usage check passed. No sessions remain. See docs/progress/access-pilot-1216.md for the field logger warnings, routing tradeoffs and limits. Windows archive `D:/kelvin/bench-runs/access-four-1216`.

## 2026-12-16 · Per-operation agent review

Both interrupted Sonnet 5.5 workers resumed and finished. The shared v02 working tree remains uncommitted. No paid comparison or publication. Windows workspace checks passed on the private build snapshot 431385297. The live access test now finds all 212 Python helpers in script help. It had missed all 212. Tests passed for restoring reverted boards and replaced variables, and rejecting a stale recovery copy. The Windows KiCad comparison found zero differences across 243,313 helper cases. See docs/audit/2026-12-16/README.md for the snapshots, limits and remaining work. Logs are in C:/kelvin-build/tmp-v02-seat-app1/access16 on the PC.

The review maps 1,087 entries, 3,595 Python definitions and 218 classes. Search found the intended operation in the first three results on 426/673 independent requests, up from 153/673 on 1220a9cf9. Script search reached 58/72. These are offline tests. Live GUI recovery, the full oracle, remaining mutations and end-to-end model costs are unverified.

## 2026-12-16 · Agent access sweep

The [access checks](docs/progress/agent-sweep-1215.md) cover shell, MCP, script discovery and retained results. Windows snapshot 1220a9cf9 passed the workspace check, source scans, agent text, 640 Rust tests and the offline replays. The workflow runner passed 108 checks and skipped three. The test for attached saves now waits for its history writer before cleanup. All 50 attached tests passed. Three runs met both MCP latency limits after loading script helpers on demand. Earlier focused engine and API results, measurements and limits are in the report. Logs are in proof-lat12.log, proof-app13.log, proof-repeat14.log and sweep16/lazy under C:/kelvin-build/tmp-v02-seat-app1. The dedicated target was cleaned. These changes are local on v02. No paid run or publication.

## 2026-12-15 · Agent context and saved results

[Review of 24 pairs and offline evidence](docs/progress/agent-reuse-1215.md). Windows reproduced the stale teardrop issue and a DIP numbering hazard. The new path connects the two requested routes without clearing pad settings. Follow-up review queries can operate on a previous result. We fixed a counts-only cursor regression. Windows passed 498 Rust tests across the selected suites, 108 workflow checks and 32 parts and setup checks. No new paid run. See the report for ignored and untested cases.

## 2026-12-15 · Four fresh Sonnet 5.5 pairs

[Results and transcript findings](docs/progress/pins-pilot-1215.md) cover all eight sessions. Both tools passed four tasks. Kelvin used 37% more tokens and cost 7% less. Review accounted for the token deficit. Both agents missed the U101 silk issue and named a different net on the spacing defect. Board design, setup and routing were outside this draw.

## 2026-12-15 · Agent workflows across seven categories

[Agent workflow evidence](docs/progress/agent-coverage-1215.md#pin-filters-rotated-parts-and-repair-instructions) covers all seven categories. Windows passed 460 Rust tests and 218 scripted checks. Three scenarios remain untested. The ESP32 replay still has 17 silkscreen warnings. No fresh paired benchmark ran.

## 2026-12-15 · Batch library checks and board preflight

[Follow-up measurements](docs/progress/agent-coverage-1215.md#follow-up-on-library-work-placement-and-measurements) cover pin and pad lookup, missing connected pads, scoped setup reads, layer inventory and combined simulation readings. Windows passed 254 Rust tests and 44 guide checks. One release test was ignored. No new paid run.

## 2026-12-15 · Agent workflow fixes

[Evidence from 20 historical pairs and offline checks](docs/progress/agent-coverage-1215.md). The known ESP32 example connected 20/20 remaining links with three anchors. It retains 17 silk warnings. No new paid comparison or release.

## 2026-12-15 · Fresh Sonnet 5.5 benchmark

[Four paired tasks](docs/progress/columns-pilot-1215.md) finished under plan `e07c4f004b0b`. Both passed 4/4. Kelvin used 6,995,542 tokens and 107 calls against KiCad’s 2,422,618 and 41. Review missed U703 on both sides. Investigate recovery after external file changes and missing mask, paste and silk layers on initial export. No paid sessions remain. No product changes.

## 2026-12-15 · Columns in saved agent results

[Replay and limits](docs/progress/agent-paths-1215.md#reading-columns-from-a-saved-result). Agents can select a field from each array row in a snapshot. An invalid batch names each failed path. Reading 13 IDs took one call and 224 reply bytes. The Windows run passed 62 focused tests and 44 guide checks. Changes are local to `v02`. No paid run or Mac installation.

## 2026-12-15 · Conflicting Gerbers and requested sweep readings

[Reproduction and limits](docs/progress/agent-paths-1215.md#conflicting-gerbers-and-requested-sweep-readings). Five previously accepted bad folders now fail. The simulator reads up to eight points per signal and identifies interpolated values. All 55 focused tests and 44 installed guide checks passed on Windows. Changes are local to `v02`. No paid run or Mac installation.

## 2026-12-15 · Fabrication layer checks and AC gain

[Reproduction and limits](docs/progress/agent-paths-1215.md#gerber-layer-assignments-and-ac-gain). The fabrication verifier checks layer assignments against file headers. The standalone simulator measures AC voltage ratios, including differential inputs. All 50 focused tests passed on Windows. The changes are local to `v02`. No Mac installation or paid run.

## 2026-12-15 · Focused agent inspections

[Checks and limits](docs/progress/agent-paths-1215.md#focused-inspections-and-marker-positions). Agents can request board checks, schematic checks and review separately. The reports preserve marker positions and flag capped counts and disabled rules. The Windows replay, 31 focused Rust tests and 44 guide checks passed. Changes are local to `v02`. No paid comparison or Mac installation.

## 2026-12-15 · Drill geometry, job references and differential voltage

[Verification and limits](docs/progress/agent-paths-1215.md#drill-locations-job-files-and-differential-voltages). The Windows CLI now catches misplaced holes and stale Gerber job references. The simulator measures `V(a,b)` directly. All 48 focused Rust tests passed. The changes are local to `v02`. No paid run or Mac installation.

## 2026-12-15 · Agent follow-up on saved results, SPICE and fabrication

[Reproduction and limits](docs/progress/agent-paths-1215.md#follow-up-on-review-simulation-and-fabrication). The Windows replay retrieved all 13 findings in order, reported two misspelled probes in one response and verified a fresh JLCPCB ZIP after corrupting the first one. All 62 focused Rust tests passed. Changes remain local to `v02`. No paid run is queued.

## 2026-12-15 · Agent efficiency and fabrication checks

[Root causes, changes and replay](docs/progress/agent-paths-1215.md). The Windows replay reproduced stale zone markers, unnecessary inspection detail and a matching ZIP that concealed a failed preflight. The first offline workflow run passed 108 checks with three cases outside its coverage. After the preflight fix, 131 focused Rust tests, 44 installed guide checks and 19 workflow checks passed. The Windows workspace check passed with warnings. No paid run is queued.

## 2026-12-15 · Four fresh Sonnet 5.5 pairs

The [paired benchmark](docs/progress/wide-pilot-1215.md) finished at 07:46 UTC. Both passed 4/4. Kelvin used 597,290 tokens and $0.4308 against 1,340,239 and $0.7579. Review drove 97.8% of the token gap. Kelvin still used more tokens on fabrication and simulation. Review exposed a misleading field lookup hint for string results and a stale-fill diagnosis. KiCad review time includes a blocked background script. No more paid jobs are queued.

## 2026-12-15 · Agent inspection and smaller replies

The local `v02` build adds one-call inspection, reusable script results, compact fabrication checks, more reliable lookups and smaller board pictures on request. [Agent efficiency changes](docs/progress/efficiency-wide-1214.md) records the Windows evidence and three coverage gaps. All 108 offline checks passed across 18 scenarios. Legacy save refusals now keep the complete rule list. No new paid run is authorized or underway.

## 2026-12-14 · Four new pairs after the board finishing changes

The [Sonnet 5.5 run](docs/progress/finish-pilot-1214.md) finished at 20:29 UTC. Both passed 4/4. Kelvin used 1,363,206 tokens and 43 calls for $1.0048 against 693,262 tokens and 24 calls for $0.7987. Review accounted for 92.7% of the token gap. Both reports identified a thin track that the grader missed because it rejected “wide”. All eight sessions are fully metered. No further paid trials are authorized.

## 2026-12-14 · Finishing a board from an agent session

Implemented local power fanout, checked copper alternatives, actionable command errors, retrievable rule and routing details, exact checks after Undo, and flat fabrication delivery with selectable BOM columns. [Evidence and limits](docs/progress/parts-pilot-1214.md#offline-follow-up-on-the-completed-room-node-board) and [replay instructions](docs/audit/2026-12-14/README.md#finish-a-routed-design).

The final Windows workspace check and ten gates passed. All 130 targeted tests, 24 board checks, 44 guide checks and 34 library checks passed. KiCad with stock libraries found no DRC, ERC, connectivity or parity problems before or after on room-node. J1.A12 stayed routed without a separate local connection inside 1 mm. No paid comparison ran. The changes remain local on the existing v02 worktree.

## 2026-12-14 · Four fresh pairs after the parts and setup changes

The [new Sonnet 5.5 comparison](docs/progress/parts-pilot-1214.md) finished at 19:21 UTC. Kelvin passed 4/4. KiCad passed 3/4 and timed out on routing with one new thermal relief error. On the three fully metered pairs, Kelvin used 2.91 times the tokens, 74 calls against 30, and cost 29% more. Design accounted for 95.5% of the token gap. No paid trials remain authorized.

## 2026-12-14 · Package creation and manufacturing setup

The [implementation and evidence](docs/progress/agent-parts-1214.md) cover checked project registration, package pin mapping, preset and impedance setup, class preservation and context accounting. This is local work on `v02`. The paid pilots remain closed.

## 2026-12-14 · Fewer agent calls for libraries, setup and routing

The [offline follow-up](docs/progress/paired-1214.md#follow-up-after-the-four-pairs) adds linked parts, draft previews, compact stackup input and an inspectable routing summary to local `v02`. The Windows tests use scratch designs. The two paid pilots remain closed. The old model results still stand until an independently authorized comparison.

## 2026-12-14 · Four fresh comparisons

The user approved one new run of [four matched tasks](docs/progress/paired-1214.md) on Sonnet 5.5. All eight trials passed. Kelvin used 1,371,926 tokens and cost $0.7905. KiCad used 536,663 and cost $0.6036. Kelvin cost less on three tasks. Its library task alone cost $0.2880 more than KiCad's. The stopped pilot remains separate.

## 2026-12-14 · Earlier paired agent pilot

The user stopped the [eight-pair pilot](docs/progress/paired-1214.md) after five trials. Two complete pairs showed extra search, repeated project reads and verbose rule approval. Keep the remaining tasks sealed. Do not resume this pilot.

Six Sonnet 5.5 High workers and the orchestrator addressed the [pilot failures](docs/progress/paired-1214.md#offline-fixes). Windows snapshot `9a3495893` passed 265 focused tests, 105 workflow checks, 41 installed-guide checks, 31 replays and the workspace check. On the completed setup task, two scripted calls produced the exact class and variable lists. KiCad found zero errors and zero unconnected items. The installed Mac bundle and the frozen pilot binary predate these changes.

## 2026-12-14 · Agent workflow integration

[Integration and evidence](docs/progress/agent-workflows-1214.md) covers the local v02 changes. The Windows CLI passed 105 workflow checks, 36 installed-guide checks, 31 replays and the locked workspace check. The record lists remaining app, recovery and review evidence. The installed Mac bundle predates these changes. Keep the earlier pilot sealed. No paid comparison or publication.

## 2026-12-14 · Agent workflow design

The [implementation plan](docs/plans/2026-12-14-agent-workflows.md) covers search, edits, errors, checks, routing, recovery and delivery. The first end-to-end test starts with a plain-language search and ends with a verified field edit. See the integration record above for the results. Publication remains on hold.

## 2026-12-14 · Local Mac candidate

The [shipping plan](docs/plans/2026-12-14-ship.md) holds publication. Local fixes on top of `12f238116` cover the Mac launch and quit crashes, a launch stall, opening the requested schematic, project creation, stacked pins, stock libraries, checked saves, draft recovery, fabrication parity and the agent guide. The [current test record](docs/progress/release-checks.md) distinguishes local evidence from the earlier Windows and Linux runs. Keep the paid benchmark stopped. The old comparison used a guided KiCad arm and cannot establish the effect of these fixes.

## 2026-12-14 · Board editor concepts

The user chose the bottom palette, right Checks panel and compact agent bar. Updated [AGENTS.md](AGENTS.md#interface-work), the [design bar](docs/design-bar.md#editor-decisions) and [screen grades](docs/screen-grades.md). The [16-task plan](docs/plans/2026-12-14-editor-ux.md) starts with a baseline on the Mac mini. No product code or settings changed. All six reference PNGs match the originals byte for byte. All 61 capture filters match the installed build's 1,278 scenes. The scene contract tags 40 for the matrix and 36 for separate onboarding review. These counts describe the inventory. Implementation, screenshot grades and hardware tests remain open.

The third pass proposes a right Checks panel, a one-line agent prompt in place of the tools, an on-sheet preview and linked board and 3D selection. Compared six generated views. The Mac automatic wheel formula in `canvas/wheel.rs` takes 100% to 50%, 39.1% or 35% when 40 points of outward scroll arrive in one, two or four equal events. A simulated exponential response reached 83.3% in all three cases. Verify wheel events, pinch and momentum on hardware before tuning. No app or settings changes.

The second pass keeps editing tools out of the title bar. The proposal combines a short bottom palette, compact selection fields and a pad menu that shows the configured routing shortcut. Across eight pads in the generated images, estimated round trips to Route averaged 840 px for the bottom palette, 900 px for the rail, 950 px for the first Inspect header and 1,220 px for the sidebar at a common width of 1,440 px. These distances do not measure task time. Test bottom-edge routing at high zoom before adopting the palette.

Compared three macropad mockups with the owner's screenshot. The proposed default keeps the tools fixed and puts selection properties below Layers. Routing shows clearance on the board. Placement shows switch spacing during a drag. No app changes. In the 728 px preview, the demo's route button moved 39 px with the inline label and 0 px without it. The app inserts the label in `shell/board_strip.rs` and refits a fitted canvas on panel changes in `shell/dock.rs`. Still to test in Kelvin: switching tools in a narrow window, keeping a pad under the pointer when panels change, and inspecting a board with many layers.

## 2026-12-13 · MacBook test build and agent review

[Findings and proposed fixes](docs/plans/2026-12-13-agent-workflows.md) cover the stopped run, two independent reviews and fresh offline reproductions. An ad hoc signed ARM64 0.2.0 is installed in the owner’s Applications folder. The local package checks and 17 offline replay cases passed. Separate probes found that an unchecked save can persist a rejected edit and that fabrication parity can miss an unsaved schematic change. Keep agent edits on copies. Resolve both before relying on automated delivery. Paid and speed runs remain stopped.

## 2026-12-13 · Release integration

The [execution log](docs/progress/release-exec.md) tracks the original 165 packages. The [13 additional cards](docs/progress/build-1212.md) landed on local `v02` at `a39a9481f`. The [recovery and retry](docs/progress/build-14.md) and [approval](docs/progress/build-15.md) fixes landed at `1a5d4f497` after [17 replay checks](docs/audit/2026-12-12/replay.py). [Daily workflows](docs/progress/build-20.md) exposed three layout bugs fixed by `ea1e78902`. The [offline launch probe](docs/progress/build-21.md) landed at `b897ac826`. The router candidate and release gates remain separate. The [router integration](docs/progress/router-integration.md) landed at `fb9e7544e`. The follow-up at `aefa161e5` connects all 86 Pic and 48 Sonde connections twice, with no new KiCad DRC errors. At `5f2e906d3` both power samples lost their final acute junction with no new KiCad errors or changed capacitor paths. At `dcec758de`, bus classification corrected 170 development labels and the two large local repairs kept two more original tracks each. At `0714d25f3`, Byte0 reached 6/9 twice and development mismatches fell to 134. Thor timed out with 4/32 clean connections. Sonde still exceeds the edit limit. [Router measurements and remaining gaps](docs/progress/router-integration.md) include the rejected checkpoint trial. The 97f7f88f0 update returned 11/32 on Thor before timeout with no new violations. Of the original 165 packages, 150 passed, 12 have code with open router targets, and L2, L3 and conditional A9b remain. The owner prioritized release checks over more speed work. The [release checks](docs/progress/release-checks.md) started on the same tree. At `c92beca0e`, Windows G0, G1 and G3 passed on the first candidate. Retests covered the printer picker, focus, cached board, fabrication outputs and engine test inventory. The first Linux archive built and drew the setup and board views. At `dd146730f` the zoom and edit repair passed five focused tests, 86 ordinary renderer tests and all 33 release renderer cases run serially. Both rehearsal archives passed their scripted checks on Linux and Windows. At `87f49849a`, 28 large-board boundary comparisons, the three original span checks and 39 KiTherm upgrade, fill and rule comparisons passed. Corrected the project shown after setup and the agent proposal views. At `218fa1605`, both missing copper reports and the inverter refill are fixed. The combined rerun matched all 301 available DRC reports and all 6,769 zones. At `e2094f2ac` all 30 board PDFs and 11 export controls matched. The corrected KiTherm schematic PDF and Neotron SVG and PDF matched too. At `91bda2770`, the independent sweep of 1,221 cases is complete. The [gate record](docs/progress/release-checks.md) separates the earlier 122 differences from retests, including 269 placement files, 147 schematic PDFs and 433 SVG matches. At `b59a32e3c`, the Windows rerun passed all 1,279 captures and another 1,076 launches matched by scene. The two earlier access violations and one timeout remain unexplained. The independent retest matched all 18 fills. Of the previously differing reports, 14 board and 12 schematic checks still differed. See the [electrical comparisons](docs/progress/release-checks.md#independent-electrical-reports). GitHub main reached b59a32e3c. The owner stopped the Sonnet 5.5 comparison after 31 scored jobs. The [transcript review](docs/progress/agent-efficiency-2026-12-13.md) covers eight matched design pairs, two routing timeouts and every retained session. Keep paid and speed runs stopped. The Mac package, desktop checks, study and launch measurements remain open.

[Earlier milestones, audits and handoffs](https://github.com/perara/kelvin/blob/7942f652f09f1232400b645dd0fa14afd16fa14e/progress.md)
