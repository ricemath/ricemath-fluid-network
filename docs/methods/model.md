# Methods: model

## Tank::check

Checks the tank: elevation finite; 0 <= min_level <= init_level <= max_level, all finite; diameter finite and > 0. The error names the field. No equation.

## Network::nodes

Returns the number of junctions plus the number of fixed-head nodes.

## Network::check

Checks in order: each junction has a finite elevation and demand; at least one fixed-head node and each head finite; at least one pipe, and each pipe has start and end less than the node count and different, with length, diameter and roughness finite (and the sign rules in the code). The first fault returns an error that names the field.

## Options::standard

Returns tolerance = sqrt(eps) of the type and max_iterations = 100. These are the options that the fixtures use; they are a choice of this crate.

## Options::check

Checks the options: tolerance finite and > 0, max_iterations > 0. The error names `options`.

## work_len

Returns the length of the `work` slice for a solve with the given junction and pipe counts. It is a fixed count of values for each junction, each pipe and each matrix entry, as the function states.

## check_slices

Checks that the `work`, `heads` and `flows` slices are long enough: `work.len() >= work_len(..)` (name `work`), and the lengths of heads and flows against the network. The first fault returns an error that names the slice.
