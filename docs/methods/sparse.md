# Methods: sparse

## sparse_pcg_solve

Solves A x = b for a symmetric positive definite sparse A in compressed row form (`row_ptr`, `col`, `val`) by the preconditioned conjugate gradient method. The caller gives x as the start and the `work` slice; the stop rule `PcgStop` sets the tolerance and the iteration limit; a run that does not meet it returns an error. No outside source was read and no derivation is written; gap.
