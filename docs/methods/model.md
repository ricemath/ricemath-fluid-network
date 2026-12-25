# Methods: model

## Tank::check

Checks the tank: elevation finite; 0 <= min_level <= init_level <= max_level, all finite; diameter finite and > 0. The error names the field. No equation.

## Network::nodes

Returns the number of junctions plus the number of fixed-head nodes.

## Network::check

Checks in this order and returns an error at the first fault. (1) `junctions`: each elevation and demand finite. (2) `fixed`: at least one fixed-head node, each head finite. (3) `pipes`: at least one pipe; each pipe has `start` and `end` less than the node count and different; `length`, `diameter` and `roughness` finite and > 0; `minor_loss` finite and >= 0.

## Options::standard

Returns tolerance = sqrt(eps) of the type and max_iterations = 100. These are the options that the fixtures use; they are a choice of this crate.

## Options::check

Checks the options: tolerance finite and > 0, max_iterations > 0. The error names `options`.

## work_len

Returns `junctions * (junctions + 1) + 2 * pipes`: the dense matrix (junctions squared), the forcing vector (junctions) and two vectors of one value for each pipe. The counts must be small enough that this fits in `usize`; the function does not check it.

## check_slices

Checks that the `work`, `heads` and `flows` slices are long enough: `work.len() >= work_len(..)` (name `work`), and the lengths of heads and flows against the network. The first fault returns an error that names the slice.
