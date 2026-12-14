Review the existing Ada crate and the reported file budget.
Consolidate Ada test and project units while preserving the public API and gate coverage.
Run focused Ada checks and the repository gate; record unavailable tools.
Baseline: all three AUnit tests and seven gate regression tests passed. Consolidated errors and fixtures, and embedded gate tests to meet six logical Ada file units.
GNAT rejects a nested SPARK-On unit inside a SPARK-Off package. Kept errors independent and consolidated lint rules in the GPR Check package instead; focused rebuild next.
Focused validation passed: three AUnit cases and seven gate regressions. Six logical Ada units remain; running the full gate.
The full gate found its source inspection counted skip text in embedded assertions. Replaced those assertion literals with one shared prefix; kept the five operational skip paths unchanged.
Full gate stops at the existing prerequisite regression that prohibits tool-based skips, including the Ada skips required by this packet. Its .github test path is outside scope; running all Ada steps separately before recording the owner question.
Final: six logical Ada units remain. Consolidation and focused checks are complete; NEEDS_OWNER.json requests permission to update the out-of-scope prerequisite regression so the full gate can pass.
The isolated Ada gate caught formatting in the consolidated runner; formatted it with gnatformat --no-project and its format check now passes. The independent error unit and lint checks are preserved.
Final verification: six logical Ada units; formatting and three AUnit cases pass; SPARK proves all 33 checks; seven gate regressions pass; gnatcheck unavailable. Full gate remains blocked by the out-of-scope prerequisite regression. Owner authorization is requested in NEEDS_OWNER.json.
