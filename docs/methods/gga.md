# Methods: gga

## gga_solve

Finds junction heads H and pipe flows q so that h_k(q_k) = H_start - H_end for each pipe and the flows balance at each junction. Steps: check the network, the options and the slice lengths in that order; open pipes start at 1 m/s and closed pipes carry zero; each iteration builds the symmetric positive definite system A H = F from the loss slopes (`A = N diag(1/g) N^T`), solves it with `ldlt_solve`, and updates the flows. The iteration stops by the tolerance and the maximum number of iterations of the options; a run that does not converge returns an error. Source: the gradient method of Todini and Pilati (1988). Nobody here read it; gap.
