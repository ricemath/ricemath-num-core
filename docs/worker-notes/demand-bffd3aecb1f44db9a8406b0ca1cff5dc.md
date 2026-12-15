I will update the release workflow to use the organisation token only in the publish step.
I will first strengthen the existing workflow test and prove it rejects the current OIDC form.
I will add a negative case for misplaced token configuration, then run the focused test and project gate.
Only the release workflow, its test, and these required worker notes will change.
The new checks failed against the original OIDC workflow as expected. After the token change, both focused tests pass, including job-level, relocated-step, and duplicate-step token rejection. Next I will run the full gate.
All 34 gate prerequisite tests passed; fixture integrity, formatting, lint checks, and the default Rust tests passed. The gate is continuing through the remaining compatibility and build checks; the reviewed diff contains only the requested workflow/test changes and these notes.
Finished: the complete offline gate exited 0 with final line GATE GREEN. Both focused release tests passed, all 34 prerequisite tests passed, and no push, tag, or publish was performed.
