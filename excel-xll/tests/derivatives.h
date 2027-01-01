/* Included by harness.c: the temperature and composition derivative UDFs against tests/data/derivatives_t.tsv,
 * tests/data/derivatives_n.tsv and the cases of tests/fixtures/cases.tsv (read in place). */
#include <math.h>
#include <stdlib.h>

#define DER_CASES 1024
#define DER_FIELD 16
#define DER_LEN 4096
typedef struct { char name[DER_FIELD][8]; char *value[DER_FIELD]; size_t count; } der_case;
static der_case der_cases[DER_CASES];
static const char *der_field(size_t id, const char *name) {
    if (id >= DER_CASES) { return NULL; }
    for (size_t i = 0; i < der_cases[id].count; ++i) { if (strcmp(der_cases[id].name[i], name) == 0) { return der_cases[id].value[i]; } }
    return NULL;
}
static size_t der_numbers(const char *text, XLOPER12 *cells, size_t capacity) {
    size_t n = 0; char *end = NULL;
    if (text == NULL) { return 0; }
    do {
        if (n == capacity) { return 0; }
        cells[n].xltype = xltypeNum; cells[n].val.num = strtod(text, &end); ++n; text = end + 1;
    } while (*end == ',');
    return n;
}
static int der_load_cases(void) {
    FILE *file = fopen("tests/fixtures/cases.tsv", "r");
    if (file == NULL) { return 0; }
    static char buffer[1 << 20]; size_t used = 0; static char line[DER_LEN * 8];
    while (docs_line(file, line, sizeof line)) {
        if (line[0] == '#') { continue; }
        const char *id = strtok(line, "\t"); const char *field = strtok(NULL, "\t"); const char *values = strtok(NULL, "\t");
        if (id == NULL || field == NULL || values == NULL || strcmp(id, "case") == 0) { continue; }
        size_t k = (size_t)strtoul(id, NULL, 10); size_t len = strlen(values) + 1;
        if (k >= DER_CASES || used + len > sizeof buffer || der_cases[k].count == DER_FIELD || strlen(field) > 7) { continue; }
        (void)memcpy(buffer + used, values, len);
        (void)memcpy(der_cases[k].name[der_cases[k].count], field, strlen(field) + 1);
        der_cases[k].value[der_cases[k].count++] = buffer + used; used += len;
    }
    (void)fclose(file); return used > 0;
}
/* Packed interaction of case k: n, then length and values of a, b, e, f. */
static size_t der_pack(size_t k, XLOPER12 *cells, size_t capacity) {
    size_t pos = 0; const char *der_names[] = {"a", "b", "e", "f"};
    const char *n = der_field(k, "n"); if (n == NULL || capacity < 5) { return 0; }
    cells[pos].xltype = xltypeNum; cells[pos++].val.num = strtod(n, NULL);
    for (size_t i = 0; i < 4; ++i) {
        const char *v = der_field(k, der_names[i]); size_t m = 0;
        cells[pos].xltype = xltypeNum;
        if (v != NULL) { m = der_numbers(v, cells + pos + 1, capacity - pos - 1); }
        cells[pos].val.num = (double)m; pos += m + 1;
    }
    return pos;
}
static XLOPER12 der_view(XLOPER12 *cells, size_t n) {
    XLOPER12 out = {0}; out.xltype = xltypeMulti; out.val.array.lparray = cells;
    out.val.array.rows = 1; out.val.array.columns = (int32_t)n; return out;
}
/* Groups and interaction dimensions are distinct: psi uses m main groups. */
static size_t der_groups(size_t k, XLOPER12 *cells, size_t capacity) {
    const char *fields[] = {"R", "Q", "main", "nu"};
    const char *n = der_field(k, "n"); const char *m = der_field(k, "m");
    if (n == NULL || m == NULL || capacity < 6) { return 0; }
    cells[0].xltype = xltypeNum; cells[0].val.num = strtod(n, NULL);
    cells[1].xltype = xltypeNum; cells[1].val.num = strtod(m, NULL);
    size_t pos = 2;
    for (size_t i = 0; i < 4; ++i) {
        if (pos >= capacity) { return 0; }
        size_t count = der_numbers(der_field(k, fields[i]), cells + pos + 1, capacity - pos - 1);
        if (count == 0) { return 0; }
        cells[pos].xltype = xltypeNum; cells[pos].val.num = (double)count; pos += count + 1;
    }
    return pos;
}
static void der_unifac(HMODULE dll, const char *symbol, size_t k, double t, XLOPER12 *x, const XLOPER12 **res) {
    typedef XLOPER12 *(WINAPI *group_call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    static XLOPER12 packed[DER_LEN]; static XLOPER12 psi[DER_LEN];
    size_t gn = der_groups(k, packed, DER_LEN); size_t pn = der_pack(k, psi, DER_LEN);
    const char *m = der_field(k, "m"); FARPROC address = GetProcAddress(dll, symbol);
    if (gn == 0 || pn == 0 || m == NULL || address == NULL) { return; }
    psi[0].val.num = strtod(m, NULL);
    XLOPER12 g = der_view(packed, gn); XLOPER12 p = der_view(psi, pn);
    group_call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);
    *res = call(&g, &p, t, x);
}
static XLOPER12 der_pack_buf[DER_LEN]; static XLOPER12 der_rs[DER_LEN]; static XLOPER12 der_qs[DER_LEN];
static XLOPER12 der_al[DER_LEN]; static XLOPER12 der_ad[DER_LEN];
static void der_call(HMODULE dll, const char *name, size_t k, double t, XLOPER12 *x, const XLOPER12 **res) {
    typedef XLOPER12 *(WINAPI *w_call)(XLOPER12 *, double, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *q_call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    XLOPER12 *pack = der_pack_buf; XLOPER12 *rs = der_rs; XLOPER12 *qs = der_qs; XLOPER12 *al = der_al; XLOPER12 *ad = der_ad;
    *res = NULL;
    char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%.80s", name);
    if (strncmp(name, "unifac", 6) == 0) { der_unifac(dll, symbol, k, t, x, res); return; }
    FARPROC address = GetProcAddress(dll, symbol);
    size_t pn = der_pack(k, pack, DER_LEN);
    if (address == NULL || pn == 0) { return; }
    XLOPER12 p = der_view(pack, pn);
    if (strncmp(name, "wilson", 6) == 0) { w_call c = NULL; memcpy((void *)&c, (const void *)&address, sizeof c); *res = c(&p, t, x); return; }
    q_call c = NULL; memcpy((void *)&c, (const void *)&address, sizeof c);
    if (strncmp(name, "uniquac", 7) == 0) {
        size_t rn = der_numbers(der_field(k, "r"), rs, DER_LEN); size_t qn = der_numbers(der_field(k, "q"), qs, DER_LEN);
        XLOPER12 r = der_view(rs, rn); XLOPER12 q = der_view(qs, qn); *res = c(&r, &q, &p, t, x); return;
    }
    size_t an = der_numbers(der_field(k, "alpha"), al, DER_LEN);
    if (an == 0) { return; }
    for (size_t i = 0; i < an; ++i) { ad[i].xltype = xltypeNum; ad[i].val.num = al[i].val.num / 1024.0; }
    XLOPER12 a = der_view(al, an); XLOPER12 d = der_view(ad, an); *res = c(&p, &a, &d, t, x);
}
static int der_row(HMODULE dll, char *line) {
    char *f[7] = {0}; size_t count = 0; char *tok = strtok(line, "\t");
    while (tok != NULL && count < 7) { f[count++] = tok; tok = strtok(NULL, "\t"); }
    if (count != 7) { return 0; }
    static XLOPER12 xs[DER_LEN]; static XLOPER12 want[DER_LEN];
    size_t xn = der_numbers(f[3], xs, DER_LEN); size_t wn = der_numbers(f[4], want, DER_LEN);
    if (xn == 0 || wn == 0) { return 0; }
    XLOPER12 x = der_view(xs, xn);
    const XLOPER12 *out = NULL; der_call(dll, f[0], (size_t)strtoul(f[1], NULL, 10), strtod(f[2], NULL), &x, &out);
    double bound = strtod(f[5], NULL) * strtod(f[6], NULL) * 2.220446049250313e-16;
    if (out == NULL) { return 0; }
    if (wn == 1 && out->xltype == xltypeNum) { return fabs(out->val.num - want[0].val.num) <= bound; }
    if (out->xltype != xltypeMulti || (size_t)out->val.array.columns != wn) { return 0; }
    for (size_t i = 0; i < wn; ++i) {
        if (!(fabs(out->val.array.lparray[i].val.num - want[i].val.num) <= bound)) { return 0; }
    }
    return 1;
}
static unsigned der_file(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "Missing %s\n", path); return 1; }
    static char line[DER_LEN * 16]; unsigned rows = 0; unsigned bad = 0;
    while (docs_line(file, line, sizeof line)) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        ++rows; if (!der_row(dll, line)) { ++bad; (void)fprintf(stderr, "XLL derivative row %u of %s differs\n", rows, path); }
    }
    (void)fclose(file); return rows == 0 ? 1 : bad;
}
static unsigned derivatives_check(HMODULE dll) {
    if (!der_load_cases()) { (void)fprintf(stderr, "Missing cases\n"); return 1; }
    unsigned bad = der_file(dll, "tests/data/derivatives_t.tsv") + der_file(dll, "tests/data/derivatives_n.tsv") + der_file(dll, "tests/data/unifac_derivatives.tsv");
    /* One invalid input per function: a zero temperature gives #NUM!. */
    static XLOPER12 xs[8]; size_t xn = der_numbers("1,2", xs, 8); XLOPER12 x = der_view(xs, xn);
    const char *const der_names[] = {"wilson_ln_gamma_dt", "wilson_ln_gamma_dn", "wilson_excess_enthalpy", "nrtl_ln_gamma_dt",
        "nrtl_excess_enthalpy", "uniquac_ln_gamma_dt", "uniquac_excess_enthalpy", "unifac_ln_gamma_dt", "unifac_ln_gamma_dn", "unifac_excess_enthalpy",
        "unifac_dortmund_ln_gamma_dt", "unifac_dortmund_ln_gamma_dn", "unifac_dortmund_excess_enthalpy"};
    for (size_t i = 0; i < sizeof der_names / sizeof der_names[0]; ++i) {
        size_t k = 201;
        if (der_names[i][0] == 'w') { k = 1; }
        if (der_names[i][0] == 'n') { k = 101; }
        if (strncmp(der_names[i], "unifac", 6) == 0) { k = 301; }
        const XLOPER12 *invalid = NULL; der_call(dll, der_names[i], k, 0.0, &x, &invalid);
        if (invalid == NULL || invalid->xltype != xltypeErr || invalid->val.err != xlerrNum) { ++bad; (void)fprintf(stderr, "XLL %s: no #NUM!\n", der_names[i]); }
    }
    (void)printf("XLL derivatives: %u failures\n", bad); return bad;
}
