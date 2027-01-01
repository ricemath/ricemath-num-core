I will inspect the fraction declarations and existing Blood conventions before changing the authorized slice.
I will preserve Rust operations, error ordering, and fixtures while adding native tests and text replay cases.
I will check the required tools offline and run focused validation; the whole gate is reserved for merge tests.
The native tests first failed on the absent Fraction type; the eight entry points now use shared two-word arithmetic, with signed words exposed as tuples.
All 20 native tests passed. Added decimal Rust rows and independent Blood replay inputs; mw-test cannot invoke Rust here because it adds unsupported --collect-only.
Replay now covers all eight entry points with an independent inventory and decimal signed-word formatting. Fixed Blood borrow syntax while compiling its new native inventory test.
The full requested offline Rust test command passed. Blood check identified one remaining ownership transfer in the replay inventory; replacing it with a clone before rerunning.
All 22 native tests pass. Addressed lint feedback by splitting the Rust case printer and making ASCII proof explicit; no compiler fault or omission has been needed.
Blood check, 22 native tests, zero-finding lint, build, exact replay of 1592 rows, and removed/duplicated/changed-row rejection pass. Rust clippy, formatting, fixture integrity and bibliography checks pass.
Moved the check-package inventory test into a proper _tests.blood file. Updating the importer Node assertions (within packet tests/** scope) is necessary to preserve the gate after adding decimal fraction rows.
