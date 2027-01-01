/* Given the C utility API, worksheet calls must match it and reject invalid counts. */
static unsigned language_gaps_check(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *length_call)(double);
    typedef XLOPER12 *(WINAPI *version_call)(void);
    typedef int32_t (*length_core)(size_t, size_t *, rm_activity_error_detail *);
    const char *const symbols[] = {"xll_unifac_dt_work_len", "xll_unifac_dn_work_len"};
    const length_core core[] = {rm_activity_unifac_dt_work_len, rm_activity_unifac_dn_work_len};
    const size_t counts[] = {0, 1, 5, 17};
    const double invalid[] = {-1, 0.5, INFINITY, NAN, 2147483648.0};
    unsigned bad = 0;
    for (size_t i = 0; i < 2; ++i) {
        FARPROC address = GetProcAddress(dll, symbols[i]); length_call call = NULL;
        memcpy((void *)&call, (const void *)&address, sizeof call);
        if (call == NULL) { ++bad; continue; }
        for (size_t j = 0; j < sizeof counts / sizeof counts[0]; ++j) {
            size_t want = 0; int32_t status = core[i](counts[j], &want, NULL);
            const XLOPER12 *out = call((double)counts[j]);
            if (status != 0 || out == NULL || out->xltype != xltypeNum || out->val.num != (double)want) { ++bad; }
        }
        for (size_t j = 0; j < sizeof invalid / sizeof invalid[0]; ++j) {
            const XLOPER12 *out = call(invalid[j]);
            if (out == NULL || out->xltype != xltypeErr || out->val.err != xlerrNum) { ++bad; }
        }
    }
    FARPROC address = GetProcAddress(dll, "xll_version"); version_call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL || !text_is(call(), rm_activity_version())) { ++bad; }
    (void)printf("XLL language utilities: %u failures\n", bad); return bad;
}
