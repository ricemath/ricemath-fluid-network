I will fix the reported Pyright ctypes annotation finding in the EPS curve test.
I will inspect the task files and lint configuration to keep the change within scope.
I will run the relevant type, lint, and behavior checks without running the full gate.
The helper now accepts ctypes structure, double, size_t, and uint8 classes instead of bare type; Pyright and focused Ruff both pass. Behavior checks and workspace Clippy are running; fixture integrity and the lint baseline checker already pass.
