# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the dependency rule, the bit rule, the
fixture rule, the row rules, the citation rule and lint standard v1. They apply to every task here and
override convenience.

Short form: `libm` only; never type a fixture value; never read Numerical Recipes, GSL or other GPL/LGPL
code; no `f32`/`f64` bit may change; put a new file in a folder, never in the repository root; never
write a citation locator you did not read; no `allow` lint attribute, no weaker `tools/lint/`; do not
publish or push; keep `tools/gate.sh` green (`GATE GREEN`).
