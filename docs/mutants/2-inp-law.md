Mutants not caught before this row: 3; killed by this row: 2; listed as equivalent: 1.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/law.rs `pipe_loss` (`pipe.minor_loss > T::ZERO`) | `>` to `>=` | With `minor_loss` equal to 0 the branch adds `minor_loss(q, d, 0)`, which is `[0, 0]` (both results are `k` times a finite value), and a finite value plus 0 has the same bits, while a case where the law value is finite and `q / area` overflows cannot be reached because the pipe law overflows first. |

Killed: src/inp.rs `number` (`&&` to `||`) by `number_rejects_value_that_overflows_the_target_type`;
src/model.rs `Network::check` (`<` to `<=` on a node index) by `network_check_node_index_equal_to_count`.
The test `pipe_loss_minor_loss_boundary` fixes the `minor_loss` equal to 0 boundary as a bit-exact result.
