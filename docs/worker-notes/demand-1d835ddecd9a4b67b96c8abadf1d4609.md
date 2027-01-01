Implement public bulk declarations 10–18 in Blood, preserving existing slice.
Read repository scope and local tool rules before edits; compare Rust operations and error order.
Extend adjacent Blood tests, Rust table cases, and replay dispatch; run focused offline checks.
Identified declarations 10–18; no generic functions in this slice. CodeGraph index is empty; reading source directly.
Added failing adjacent tests for summary accessors, limit errors/saturation, and histogram caller storage before implementation.
Baseline failed as expected on missing LimitCount/Histogram. Implemented nine declarations; checking caller-slice support before replay expansion.
Checked middle-slice implementation against compiler; next resolve any slice ownership diagnostics, then add fresh table/replay cases.
Added fresh Rust table and independent Blood replay inventories for all nine functions, including limits with signed zero/NaN payloads and histogram validation.
Replay expansion now includes summary moment/extreme outputs; checking compiler diagnostics and existing inventory tests next.
Extended adjacent tests for every histogram rejection, rounded edges, saturation, signed zero and large moments; expanded existing Node replay inventory without weakening fault detection.
Running focused Rust tests via mw-test --full because automatic selection incorrectly added pytest --collect-only to cargo; native Blood and lint checks running separately.
Focused Rust tests passed (25). Lint required splitting long table generators; fixing replay slice ownership without changing numeric functions.
Native checks passed 44 tests and 3131 replay lines. Added explicit histogram lists and limit counter inputs to table keys; checking encoding again.
Recorded reduced compiler ownership refusal and fixed-array workaround in blood/COMPILER-BUGS.md; no failing Blood source remains. All nine functions are ported.
