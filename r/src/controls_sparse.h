/* Native storage belongs to this call; input R vectors are never modified. */
static SEXP control_result(int32_t code, const Detail *d, size_t changed, const double *links, size_t n) {
    const char *names[] = {"changed", "links", ""};
    SEXP value = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(value, 0, Rf_ScalarLogical(changed != 0));
    SET_VECTOR_ELT(value, 1, reals(links, n));
    SEXP out = result(code, d, value);
    UNPROTECT(1);
    return out;
}

static SEXP w_controls(SEXP mode, SEXP elevations, SEXP fixed, SEXP simple, SEXP rules,
                       SEXP heads, SEXP previous, SEXP time, SEXP links) {
    size_t nj = (size_t)XLENGTH(elevations), nf = (size_t)XLENGTH(fixed);
    size_t ns = (size_t)XLENGTH(simple), nr = (size_t)XLENGTH(rules), nl = (size_t)XLENGTH(links);
    if (nl % 2 != 0) Rf_error("links needs open, setting pairs");
    const double *e = vec(elevations, -1), *f = vec(fixed, -1), *s = vec(simple, -1), *r = vec(rules, -1);
    const double *h = vec(heads, -1), *p = vec(previous, -1), *l = vec(links, -1);
    size_t total = nj + nf + ns + nr + nl;
    /* Each encoded value needs at most 256 bytes for core records and alignment;
       includes both copies of link states and the eight arena allocation paddings. */
    if (total > SIZE_MAX / 256 - 1) Rf_error("controls storage is too large");
    size_t capacity = 256 * (total + 1);
    RmSlice_u8 scratch = {zeros(capacity, 1), capacity};
    double *next = zeros(nl, sizeof *next);
    if (nl > 0) memcpy(next, l, nl * sizeof *next);
    Detail d = {0}; size_t changed = 0; int32_t code;
    switch (Rf_asInteger(mode)) {
    case 0:
        code = rm_fluidnetwork_controls_apply_time(e, nj, f, nf, s, ns, r, nr,
            XLENGTH(previous) == 0 ? 0 : p[0], XLENGTH(previous) != 0, num(time), next, nl / 2, scratch, &changed, &d);
        break;
    case 1:
        code = rm_fluidnetwork_controls_apply_pressure(e, nj, f, nf, s, ns, r, nr,
            h, (size_t)XLENGTH(heads), next, nl / 2, scratch, &changed, &d);
        break;
    default:
        code = rm_fluidnetwork_controls_apply_rules(e, nj, f, nf, s, ns, r, nr,
            h, (size_t)XLENGTH(heads), num(time), l, next, nl / 2, scratch, &changed, &d);
    }
    return control_result(code, &d, changed, next, nl);
}

static size_t *indices_of(SEXP input) {
    const double *v = vec(input, -1);
    size_t n = (size_t)XLENGTH(input);
    size_t *out = zeros(n, sizeof *out);
    for (size_t i = 0; i < n; i++) {
        if (!R_FINITE(v[i]) || v[i] < 0 || v[i] >= (double)SIZE_MAX || floor(v[i]) != v[i])
            Rf_error("CSR indices must be nonnegative whole numbers that fit size_t");
        out[i] = (size_t)v[i];
    }
    return out;
}

static SEXP w_sparse_pcg_solve(SEXP row_ptr, SEXP col, SEXP val, SEXP b, SEXP x, SEXP tolerance, SEXP max_iterations) {
    size_t n = (size_t)XLENGTH(b), nnz = (size_t)XLENGTH(val), iterations = 0;
    const double *values = vec(val, -1), *rhs = vec(b, -1), *start = vec(x, (R_xlen_t)n);
    size_t *rp = indices_of(row_ptr), *columns = indices_of(col);
    if ((size_t)XLENGTH(col) != nnz) Rf_error("col and val must have the same length");
    if (n > SIZE_MAX / (4 * sizeof(double))) Rf_error("PCG storage is too large");
    double *solution = zeros(n, sizeof *solution), *work = zeros(4 * n, sizeof *work);
    if (n > 0) memcpy(solution, start, n * sizeof *solution);
    Detail d = {0};
    int32_t code = rm_fluidnetwork_sparse_pcg_solve(rp, (size_t)XLENGTH(row_ptr), columns, values, nnz,
        rhs, n, solution, work, 4 * n, num(tolerance), count(max_iterations), &iterations, &d);
    const char *names[] = {"x", "iterations", ""};
    SEXP value = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(value, 0, reals(solution, n));
    SET_VECTOR_ELT(value, 1, Rf_ScalarReal((double)iterations));
    SEXP out = result(code, &d, value);
    UNPROTECT(1);
    return out;
}
