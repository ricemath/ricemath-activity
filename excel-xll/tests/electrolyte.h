/* Included by harness.c: the electrolyte UDFs against tests/data/electrolyte.tsv. */
#include <math.h>
#include <stdlib.h>

typedef XLOPER12 *(WINAPI *dh_udf)(double, double, double, double);
typedef XLOPER12 *(WINAPI *eh_udf)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *pz_udf)(double, double, double, double, double, double, double, double, double, double);

/* a holds the table arguments; the Pitzer rows carry b in slot 5, which the UDF does not take. */
static const XLOPER12 *electrolyte_call(HMODULE dll, const char *name, const double *a, size_t n) {
    char symbol[96];
    (void)snprintf(symbol, sizeof symbol, "xll_%.80s", name);
    FARPROC address = GetProcAddress(dll, symbol);
    if (address == NULL) { return NULL; }
    if (n == 4) { dh_udf f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(a[0], a[1], a[2], a[3]); }
    if (n == 5) { eh_udf f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(a[0], a[1], a[2], a[3], a[4]); }
    if (n != 11) { return NULL; }
    pz_udf f = NULL;
    memcpy((void *)&f, (const void *)&address, sizeof f);
    return f(a[0], a[1], a[2], a[3], a[4], a[6], a[7], a[8], a[9], a[10]);
}
static int electrolyte_row(HMODULE dll, const char *line) {
    const char *args = strchr(line, '\t');
    if (args == NULL) { return 0; }
    char name[64] = {0};
    (void)snprintf(name, sizeof name, "%.*s", (int)(args - line), line);
    ++args;
    double a[11] = {0};
    size_t n = 0;
    char *end = NULL;
    do {
        if (n == 11) { return 0; }
        a[n++] = strtod(args, &end);
        args = end + 1;
    } while (*end++ == ',');
    const double want = strtod(end, NULL);
    const XLOPER12 *out = electrolyte_call(dll, name, a, n);
    return out != NULL && out->xltype == xltypeNum && fabs(out->val.num - want) <= 1e-12 * fmax(fabs(want), 1.0);
}
static unsigned electrolyte_check(HMODULE dll) {
    FILE *file = fopen("tests/data/electrolyte.tsv", "r");
    if (file == NULL) { (void)fprintf(stderr, "Missing electrolyte table\n"); return 1; }
    char line[1024];
    unsigned rows = 0;
    unsigned bad = 0;
    while (docs_line(file, line, sizeof line)) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        ++rows;
        if (!electrolyte_row(dll, line)) { (void)fprintf(stderr, "XLL electrolyte row %u differs: %s\n", rows, line); ++bad; }
    }
    (void)fclose(file);
    const XLOPER12 *invalid = electrolyte_call(dll, "dhll_ln_gamma", (const double[]){0.0, 1.0, 1.0, 0.1}, 4);
    if (invalid == NULL || invalid->xltype != xltypeErr || invalid->val.err != xlerrNum) { ++bad; }
    (void)printf("XLL electrolyte: %u rows, %u failures\n", rows, bad);
    return rows == 0 ? 1 : bad;
}
