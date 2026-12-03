I will resolve the retained Perl lint findings in the existing implementation.
I will preserve the function table, error behavior, and acceptance tests.
I will run the focused Perl checks and the configured full gate.
Only the named Perl files and this required worker record will be changed.
The retained findings are already fixed at this head: croak and the final true module value pass Perl::Critic; the FFI formatter comparison also passes. Running the full gate next to verify the pass criterion without unnecessary source changes.
