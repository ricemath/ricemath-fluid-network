I will inspect the retained Colebrook implementation and the reported spec fixture-path failure.
I will keep the implementation criteria and limit fixes to the authorized file set.
I will run the focused Rust tests and the declared gate, then record the results.
The spec checker reproduces the review failure: generated tests/data files are absent, while the relative spec path is correct. I will regenerate through the existing oracle generator.
Regenerated both data files; check_specs now passes. Focused tests exposed a central difference below Re 4000; moved its center to 4001 and corrected the law in rustdoc.
