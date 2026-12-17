/* One copy of the calls for one sample type. The including file defines
   T (sample type), CX (complex scratch type), S(name) (local name) and
   L(name) (library name). */

static T *S(input)(SEXP v)
{
    R_xlen_t n = XLENGTH(v);
    T *p = (T *)R_alloc((size_t)n + 1u, sizeof(T));
    for (R_xlen_t i = 0; i < n; i++)
        p[i] = (T)REAL(v)[i];
    return p;
}

static SEXP S(call)(int op, SEXP x_, SEXP k_, SEXP p_, SEXP aux_)
{
    const double *p = REAL(p_);
    const T *x = S(input)(x_);
    const T *k = S(input)(k_);
    size_t nx = (size_t)XLENGTH(x_), nk = (size_t)XLENGTH(k_);
    size_t nout = nx + nk, nsc = 1, written = 0, helper = 0, i;
    RmConvErrorDetail d;
    int32_t status = 0, mode = 0;
    T *out = NULL;
    memset(&d, 0, sizeof d);

    /* A failing length helper leaves the small default scratch size; the
       call below then reports the bad input. */
    if (op <= OP_CORRELATE_AUTO || op == OP_BATCH_CONVOLVE || op == OP_BATCH_CORRELATE ||
        op == OP_AXIS_CONVOLVE || op == OP_AXIS_CORRELATE)
        mode = (int32_t)p[0];
    if (op >= OP_FFTCONVOLVE && op <= OP_CORRELATE_AUTO) {
        if (L(fft_scratch_len)(nx, nk, &helper, NULL) == 0 && helper > nsc)
            nsc = helper;
        if (L(oa_scratch_len)(nx, nk, &helper, NULL) == 0 && helper > nsc)
            nsc = helper;
    }

    switch (op) {
    case OP_BATCH_CONVOLVE:
    case OP_BATCH_CORRELATE: {
        size_t nlens = (size_t)XLENGTH(aux_), longest = 0;
        size_t *lens = (size_t *)R_alloc(nlens + 1u, sizeof(size_t));
        CX *sc;
        for (i = 0; i < nlens; i++) {
            lens[i] = (size_t)REAL(aux_)[i];
            if (lens[i] > longest)
                longest = lens[i];
        }
        nout = nx + nlens * nk;
        if (L(fft_scratch_len)(longest, nk, &helper, NULL) == 0)
            nsc = helper;
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        sc = (CX *)R_alloc(nsc, sizeof(CX));
        status = (op == OP_BATCH_CONVOLVE ? L(convolve_batch) : L(correlate_batch))(
            x, nx, lens, nlens, k, nk, mode, sc, nsc, out, nout, &written, &d);
        break;
    }
    case OP_AXIS_CONVOLVE:
    case OP_AXIS_CORRELATE: {
        size_t shape[2], axis, nlane;
        T *lane;
        CX *sc;
        shape[0] = (size_t)p[1];
        shape[1] = (size_t)p[2];
        axis = (size_t)p[3];
        nout = nx + (shape[0] + shape[1]) * nk;
        nlane = 2u * (shape[0] + shape[1] + nk);
        if (axis < 2u && L(fft_scratch_len)(shape[axis], nk, &helper, NULL) == 0)
            nsc = helper;
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        lane = (T *)R_alloc(nlane + 1u, sizeof(T));
        sc = (CX *)R_alloc(nsc, sizeof(CX));
        status = (op == OP_AXIS_CONVOLVE ? L(convolve_axis) : L(correlate_axis))(
            x, nx, shape, axis, k, nk, mode, sc, nsc, lane, nlane, out, nout, &written, &d);
        break;
    }
    case OP_OVERLAP_SAVE: {
        size_t nh = nk > 0u ? nk - 1u : 0u, block = (size_t)p[0];
        T *history = (T *)R_alloc(nh + 1u, sizeof(T));
        CX *sc;
        if (L(stream_scratch_len)(nk, block, &helper, NULL) == 0)
            nsc = helper;
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        sc = (CX *)R_alloc(nsc, sizeof(CX));
        status = L(overlap_save)(x, nx, k, nk, block, sc, nsc, history, nh, out, nout,
                                 &written, &d);
        break;
    }
    case OP_DIRECT_FIR: {
        size_t nh = nk > 0u ? nk - 1u : 0u;
        T *history = (T *)R_alloc(nh + 1u, sizeof(T));
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        status = L(direct_fir)(x, nx, k, nk, history, nh, out, nout, &written, &d);
        break;
    }
    case OP_WIENER:
    case OP_WIENER_NSR:
    case OP_TIKHONOV: {
        CX *sc;
        if (L(wiener_scratch_len)(nx, &helper, NULL) == 0)
            nsc = helper;
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        sc = (CX *)R_alloc(nsc, sizeof(CX));
        if (op == OP_WIENER) {
            status = L(wiener_deconvolve)(x, nx, k, nk, (T)p[0], sc, nsc, out, nx, &written, &d);
        } else if (op == OP_WIENER_NSR) {
            status = L(wiener_deconvolve_nsr)(x, nx, k, nk, S(input)(aux_),
                                              (size_t)XLENGTH(aux_), sc, nsc, out, nx, &written,
                                              &d);
        } else {
            status = L(tikhonov_gcv)(x, nx, k, nk, (T)p[0], sc, nsc, out, &d);
            written = 1u;
        }
        break;
    }
    case OP_RICHARDSON_LUCY: {
        T *work = (T *)R_alloc(2u * nx + 1u, sizeof(T));
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        status = L(richardson_lucy)(x, nx, k, nk, (size_t)p[0], work, 2u * nx, out, nx, &written,
                                    &d);
        break;
    }
    case OP_CIRCULAR_CONVOLVE_2D:
    case OP_CIRCULAR_CORRELATE_2D:
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        status = (op == OP_CIRCULAR_CONVOLVE_2D ? L(circular_convolve_2d)
                                                : L(circular_correlate_2d))(
            x, nx, (size_t)p[0], k, nk, (size_t)p[1], out, nx, &written, &d);
        break;
    default: {
        CX *sc = (CX *)R_alloc(nsc, sizeof(CX));
        out = (T *)R_alloc(nout + 1u, sizeof(T));
        switch (op) {
        case OP_CONVOLVE:
            status = L(convolve)(x, nx, k, nk, mode, out, nout, &written, &d);
            break;
        case OP_CORRELATE:
            status = L(correlate)(x, nx, k, nk, mode, out, nout, &written, &d);
            break;
        case OP_CIRCULAR_CONVOLVE:
            status = L(circular_convolve)(x, nx, k, nk, out, nout, &written, &d);
            break;
        case OP_CIRCULAR_CORRELATE:
            status = L(circular_correlate)(x, nx, k, nk, out, nout, &written, &d);
            break;
        case OP_FFTCONVOLVE:
            status = L(fftconvolve)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        case OP_FFTCORRELATE:
            status = L(fftcorrelate)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        case OP_OACONVOLVE:
            status = L(oaconvolve)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        case OP_OACORRELATE:
            status = L(oacorrelate)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        case OP_CONVOLVE_AUTO:
            status = L(convolve_auto)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        case OP_CORRELATE_AUTO:
            status = L(correlate_auto)(x, nx, k, nk, mode, sc, nsc, out, nout, &written, &d);
            break;
        default:
            Rf_error("ricemathconv: unknown operation");
        }
    }
    }
    if (status != 0)
        return failure(status, &d);
    {
        SEXP res = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)written));
        for (i = 0; i < written; i++)
            REAL(res)[i] = (double)out[i];
        UNPROTECT(1);
        return res;
    }
}

/* Length helpers and method choice. p holds the sizes and flags. */
static SEXP S(size)(int op, const double *p)
{
    size_t a = (size_t)p[0], b = (size_t)p[1], n = 0;
    int32_t status = 0, method = 0;
    RmConvErrorDetail d;
    memset(&d, 0, sizeof d);
    switch (op) {
    case SZ_OUTPUT_LEN:
        status = L(output_len)(a, b, (int32_t)p[2], &n, &d);
        break;
    case SZ_FFT_LEN:
        status = L(fft_len)(a, b, &n, &d);
        break;
    case SZ_FFT_SCRATCH_LEN:
        status = L(fft_scratch_len)(a, b, &n, &d);
        break;
    case SZ_OA_BLOCK_LEN:
        status = L(oa_block_len)(a, b, &n, &d);
        break;
    case SZ_OA_SCRATCH_LEN:
        status = L(oa_scratch_len)(a, b, &n, &d);
        break;
    case SZ_STREAM_SCRATCH_LEN:
        status = L(stream_scratch_len)(a, b, &n, &d);
        break;
    case SZ_WIENER_SCRATCH_LEN:
        status = L(wiener_scratch_len)(a, &n, &d);
        break;
    case SZ_METHOD_COST:
        status = L(method_cost)((int32_t)p[2], a, b, (int32_t)p[3], &n, &d);
        break;
    case SZ_CHOOSE_METHOD:
        status = L(choose_method)(a, b, (int32_t)p[2], (int32_t)p[3], &method, &d);
        n = (size_t)method;
        break;
    default:
        Rf_error("ricemathconv: unknown operation");
    }
    if (status != 0)
        return failure(status, &d);
    return Rf_ScalarReal((double)n);
}
