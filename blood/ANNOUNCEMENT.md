Status: draft for the owner. Not posted.

# Announcement draft: ricemath-core for Blood

This file is a draft for the owner. Nothing in it was posted, sent or submitted. No account was made, and no issue, discussion or pull request was opened.

## Before a post, the owner checks

- The repository is public.
- The tag or commit of the install line exists. Replace `TAG-OR-COMMIT` with a full 40-hex commit that contains `blood/core`, or with a tag that `git tag -l` shows and that contains `blood/core`. No tag is recommended in `blood/README.md`.
- The rules of each venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25, see `blood/README.md`).
- The URL of the install line and of the fault report is the public URL. `Cargo.toml` names `https://github.com/ricemath/ricemath-num-core-rust`, and `blood/README.md` names `https://github.com/ricemath/ricemath-num-core.git`. The owner picks one and makes both match.

## Venues

This run had no web access. No web page was read in this run. The facts below come from the repository and from the local `blood` compiler (`blood --version` prints `blood 0.0.25`; `blood guide packages` was read offline).

- `blood guide packages` names no news place, forum, chat, discussion board or contribution page for packages. It names no general place for news of programming languages. No general place was added.
- Blood project README, link `https://github.com/anomalyco/blood`: `not read in this run`.
- Blood contribution rules, on the Blood project pages: `not read in this run`.
- Blood discussions, on the Blood project pages: `not read in this run`.
- Blood list of packages, on the Blood project pages: `not read in this run`.
- Blood chat or forum link, if the Blood project pages name one: `not read in this run`.

For each venue above, the name, the link, the posting rules, the account need, the form, and the date of reading are open. They are not filled in, because no page was read. The owner, or a later run with web access, completes each entry before a post.

## Short text (280 characters or fewer)

ricemath-core for Blood: a native Blood package for measured values with uncertainty, exact fractions and bulk summaries. No C code. Each ported function gives the same bits as the Rust library. 51 functions ported. Tested with Blood 0.0.25. Blood is pre-alpha; this package is young. MIT OR Apache-2.0. Install: blood pkg add https://github.com/ricemath/ricemath-num-core.git --rev TAG-OR-COMMIT --path blood/core

## One-paragraph text

ricemath-core for Blood is a native Blood package for measured values with uncertainty, exact fractions and summaries of many rows. It calls no C or Rust library and has no capabilities (`caps: []`). Each of the 51 ported functions gives the same bits as the Rust library, as checked by the replay tests of the repository. Rust numeric traits, dual numbers and some other parts are not in this language; the list is in the package README. The package is tested with Blood 0.0.25 only. Blood is pre-alpha, and this package is young. The licence is MIT OR Apache-2.0. To add it, run: blood pkg add https://github.com/ricemath/ricemath-num-core.git --rev TAG-OR-COMMIT --path blood/core. Report a fault at https://github.com/ricemath/ricemath-num-core.

## Long text

Title: ricemath-core for Blood: measured values, fractions and summaries

ricemath-core is a library for Blood, written as a native Blood package. It holds measured values with their standard deviation, exact fractions that are always reduced, and running summaries of many rows. Bulk calls can also count values below and above a limit, and fill an equal-width histogram.

The package has no C code and calls no C or Rust library. Its capability list is empty (`caps: []`), so it asks the host for no access.

Each ported function gives the same bits as the Rust library. The tests of the repository check this against reference values that the Rust library produces. The package has 51 ported functions. Many Rust functions are not in this language yet, for example the Rust numeric trait interface, dual numbers, and the construction of measured constants from fractions. The full list is in the package README.

This package is tested with Blood 0.0.25 only. Blood is pre-alpha and not for production use. This package is young, and its interface may change.

The licence is MIT OR Apache-2.0.

To add the package to your application, run this command in your package folder:

blood pkg add https://github.com/ricemath/ricemath-num-core.git --rev TAG-OR-COMMIT --path blood/core

Replace TAG-OR-COMMIT with a full commit that contains the package, or with a tag that exists.

To report a fault, open an issue in the repository: https://github.com/ricemath/ricemath-num-core

## Proof of each statement

Each line names the file of the repository at the head that proves the statement.

- Status line and "nothing was posted": this file, top line and the section "Before a post, the owner checks".
- "Native Blood package", `caps: []`: `blood/core/package.blood` (`Package { name: "ricemath_core", version: "0.1.3", caps: [] }`).
- "No C code", "calls no C or Rust library": `blood/README.md`, first paragraph ("The library calls no C or Rust library"); the package files in `blood/core/` are all `.blood` files (`git ls-files blood/core`).
- "Same bits as the Rust library": `blood/README.md` (the sentence on rows pushed in order) and `tests/blood_replay.mjs` (test "Replay exact results" and test "Generate reference bits").
- "51 functions ported": `blood/README.md`, the function table; the count is the number of table rows that start with a backquoted name (`grep -c '^| \`' blood/README.md` gives 51).
- Functions not in this language, and the list of names: `blood/README.md`, line starting with `Not in this language:`.
- "Tested with Blood 0.0.25": `blood/README.md`, the line "This package is tested with Blood 0.0.25 only."; `blood --version` prints `blood 0.0.25`.
- "Pre-alpha", "not for production use": `blood/README.md`, first paragraph.
- "Young": `CHANGELOG.md`, the release heading `0.1.3` (the Blood package release note for 0.1.3 is in `blood/README.md`, Release notes).
- "MIT OR Apache-2.0": `Cargo.toml` (line `license = "MIT OR Apache-2.0"`), `LICENSE-MIT`, `LICENSE-APACHE`.
- Install line: `blood/README.md`, section "Install". The line there has the placeholder `FULL_COMMIT`; this draft writes `TAG-OR-COMMIT` in its place, as the task asks.
- Fault report link: the repository URL in `blood/README.md` (install line); the issue page itself is not checked in this run (see the owner check list).
- Speed: no speed number is in this draft. `blood/PERFORMANCE.md` states that the gate makes no timing comparisons.
- Tag names: no tag is named in this draft. `git tag -l` shows `v0.1.0` and `v0.1.1`; neither is named here.
