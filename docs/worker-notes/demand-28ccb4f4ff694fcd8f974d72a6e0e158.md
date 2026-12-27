# Worker notes
- Plan: check whether tools/python/build_sdist.sh exists and what tests/notice_copies.rs covers.
- Then make the script move the three licence copies out of python/, run maturin sdist, restore them in an EXIT trap.
- Update workflows to call the script; add a Rust test for archive contents and a workflow-scan test.
- Base already has build_sdist.sh, gate step, notice_copies.rs tests. Running them now.
- Removed gate.sh line expecting python/ copies after sdist (they are absent in a fresh tree). notice_copies: 10/10 pass. Committing.
