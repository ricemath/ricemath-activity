/* Included by harness.c: the _U functions against tests/data/uncertain_reference.tsv. */
#include <math.h>
#include <stdlib.h>
typedef XLOPER12 *(WINAPI *uncertain_6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *uncertain_8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *uncertain_16)(double, double, double, double, double, double, double, double,
                                         double, double, double, double, double, double, double, double);
static int uncertain_close(double a, double b) { return fabs(a - b) <= 1e-9 * fmax(1.0, fabs(b)); }
/* Bit mask of the whole-number inputs (exact, no standard deviation) in the argument list. */
static unsigned uncertain_wholes(const char *name) {
    if (strncmp(name, "dhll", 4) == 0 || strncmp(name, "davies", 6) == 0) { return 0x6U; }
    if (strncmp(name, "edh", 3) == 0) { return 0xCU; }
    if (strncmp(name, "pitzer", 6) == 0) { return 0x1E0U; }
    return 0;
}
static size_t uncertain_numbers(char *text, double *out, size_t capacity) {
    size_t n = 0;
    for (const char *token = strtok(text, ","); token != NULL && n < capacity; token = strtok(NULL, ",")) { out[n++] = strtod(token, NULL); }
    return n;
}
static XLOPER12 *uncertain_call(FARPROC address, const double *a, size_t count) {
    uncertain_6 f6 = NULL; uncertain_8 f8 = NULL; uncertain_16 f16 = NULL;
    if (count == 6) { memcpy((void *)&f6, (const void *)&address, sizeof f6); return f6(a[0], a[1], a[2], a[3], a[4], a[5]); }
    if (count == 8) { memcpy((void *)&f8, (const void *)&address, sizeof f8); return f8(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]); }
    memcpy((void *)&f16, (const void *)&address, sizeof f16);
    return f16(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
}
typedef struct { char *fields[6]; double reals[16]; double wholes[4]; double grad[16]; size_t nr; size_t nw; } uncertain_case;
static int uncertain_parse(uncertain_case *c, char *line) {
    size_t k = 0; char *p = line;
    while (k < 6) { c->fields[k] = p; p = strchr(p, '\t'); if (p == NULL) { break; } *p++ = '\0'; ++k; }
    c->nr = uncertain_numbers(c->fields[3], c->reals, 16); c->nw = uncertain_numbers(c->fields[2], c->wholes, 4);
    return k >= 5 && uncertain_numbers(c->fields[5], c->grad, 16) == c->nr && c->nr + c->nw + c->nr <= 16;
}
static unsigned uncertain_pass(FARPROC address, const uncertain_case *c, double sd) {
    double args[16] = {0}; size_t at = 0; size_t r = 0; size_t w = 0; size_t s = c->nr + c->nw; unsigned mask = uncertain_wholes(c->fields[0]);
    for (size_t i = 0; i < c->nr + c->nw; ++i) {
        if ((mask >> i) & 1U) { args[at++] = c->wholes[w++]; } else { args[at++] = c->reals[r++]; args[s++] = sd; }
    }
    const XLOPER12 *out = uncertain_call(address, args, c->nr + c->nw + c->nr);
    size_t row = (size_t)strtoul(c->fields[1], NULL, 10);
    if (out->xltype != xltypeMulti || out->val.array.columns != 3 || (size_t)out->val.array.rows <= row) { return 1; }
    const XLOPER12 *cells = &out->val.array.lparray[3 * row];
    double sum = 0;
    for (size_t i = 0; i < c->nr; ++i) { sum += (c->grad[i] * sd) * (c->grad[i] * sd); }
    unsigned bad = 0;
    bad += !(cells[0].xltype == xltypeNum && uncertain_close(cells[0].val.num, strtod(c->fields[4], NULL)));
    bad += !(cells[1].xltype == xltypeNum && uncertain_close(cells[1].val.num, sqrt(sum)));
    bad += !(cells[2].xltype == xltypeStr && cells[2].val.str[0] == 0);
    return bad;
}
static unsigned uncertain_row(HMODULE dll, char *line) {
    uncertain_case c = {{0}, {0}, {0}, {0}, 0, 0};
    if (!uncertain_parse(&c, line)) { return 1; }
    char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s_u", c.fields[0]);
    FARPROC address = GetProcAddress(dll, symbol);
    if (address == NULL) { return 1; }
    return uncertain_pass(address, &c, 0.01) + uncertain_pass(address, &c, 0.0);
}
static unsigned uncertain_check(HMODULE dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL uncertain: reference table missing\n"); return 1; }
    char line[8192]; unsigned bad = 0; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '\0' || line[0] == '#') { continue; }
        bad += uncertain_row(dll, line); ++rows;
    }
    (void)fclose(file);
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, double, double, double, double, double); } gibbs;
    gibbs.address = GetProcAddress(dll, "xll_margules_gibbs_excess_u");
    if (gibbs.address == NULL) { return bad + 1; }
    const XLOPER12 *close_to_limit = gibbs.call(1.3, 0.7, 0.99, 0, 0, 0.01);
    bad += !(close_to_limit->xltype == xltypeMulti && close_to_limit->val.array.lparray[2].xltype == xltypeStr && close_to_limit->val.array.lparray[2].val.str[0] > 0);
    const XLOPER12 *negative = gibbs.call(1.3, 0.7, 0.35, 0, 0, -1);
    bad += !(negative->xltype == xltypeErr);
    if (bad != 0 || rows < 37) { (void)fprintf(stderr, "XLL uncertain: %u faults in %u rows\n", bad, rows); return bad + (rows < 37 ? 1 : 0); }
    return 0;
}
