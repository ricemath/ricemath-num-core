I will read the repository plan and rules before changing implementation files.
I will check for the required offline Blood toolchain before attempting the native port.
If the tool is available, I will port only the authorized modules and run focused checks.
If a named tool is missing, I will stop and report the blocker as the packet requires.
Blood 0.0.25 and its offline guides are available; initial native constructor tests fail on the absent Measured types as intended. Workspace manifests and the check entry point are written.
Native construction/accessor smoke tests pass and lint is clean. Rust aliases and const-fn syntax are rejected; checking minimal reproductions before documenting omitted interfaces rather than changing their semantics.
Expanded native tests to cover all constructor rejection classes, signed zeros, subnormals, NaN payloads, infinities, fields and failure propagation. First full run needed explicit f64 annotations in array literals; corrected them and reran native tests.
