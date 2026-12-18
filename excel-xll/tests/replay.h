/* Included by harness.c: independent wire ids keep registration omissions observable. */
#include <errno.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xll_abi.h"
#include <libloaderapi.h>
static const char *const wire_names[] = {
    "margules_ln_gamma", "margules_gibbs_excess", "van_laar_ln_gamma", "van_laar_gibbs_excess",
    "wilson_ln_gamma", "wilson_gibbs_excess", "nrtl_ln_gamma", "nrtl_gibbs_excess",
    "uniquac_ln_gamma", "uniquac_gibbs_excess", "regular_ln_gamma", "regular_gibbs_excess",
    "regular_flory_huggins_ln_gamma", "regular_flory_huggins_gibbs_excess", "unifac_ln_gamma",
    "unifac_gibbs_excess", "unifac_dortmund_ln_gamma", "unifac_dortmund_gibbs_excess", "unifac_work_len",
    "margules_ln_gamma_dx", "margules_stability", "van_laar_ln_gamma_dx", "van_laar_stability",
    "nrtl_ln_gamma_dn", "regular_ln_gamma_dn", "regular_flory_huggins_ln_gamma_dn", "uniquac_ln_gamma_dn"};
static size_t read_hex(char *text, double *values) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    const char *token = strtok(text, ",");
    while (token != NULL && n < 16384) {
        char *end = NULL; errno = 0;
        uint64_t bits = strtoull(token, &end, 16);
        if (errno != 0 || *end != '\0' || strlen(token) != 16) { return SIZE_MAX; }
        memcpy(&values[n++], &bits, sizeof bits); token = strtok(NULL, ",");
    }
    return token == NULL ? n : SIZE_MAX;
}
static XLOPER12 replay_slice(XLOPER12 *cells_in, size_t start, size_t n) {
    XLOPER12 out = {0}; out.xltype = xltypeMulti;
    out.val.array.lparray = cells_in + start; out.val.array.rows = n > 0 && n % 2 == 0 ? 2 : 1;
    out.val.array.columns = (int32_t)(n / (size_t)out.val.array.rows);
    return out;
}
static size_t wire_list(const double *a, size_t length, size_t *pos) {
    if (*pos >= length || !(a[*pos] >= 0 && a[*pos] <= (double)(length - *pos - 1))) { return SIZE_MAX; }
    size_t n = (size_t)a[*pos];
    if ((double)n != a[*pos]) { return SIZE_MAX; }
    ++*pos; size_t start = *pos; *pos += n; return start;
}
static int wire_lists(const double *a, size_t length, size_t *pos, size_t n) {
    for (size_t i = 0; i < n; ++i) { if (wire_list(a, length, pos) == SIZE_MAX) { return 0; } } return 1;
}
static int nrtl_id(size_t id) { return id == 6 || id == 7 || id == 23; }
static size_t replay_parts(size_t id, const double *a, size_t length, XLOPER12 *data, XLOPER12 *parts, size_t *tail) {
    size_t count = 0; size_t pos = 0;
    int regular = (id >= 10 && id <= 13) || id == 24 || id == 25;
    int uniquac = id == 8 || id == 9 || id == 26;
    int groups = id >= 14 && id <= 17;
    if (regular || uniquac) {
        for (size_t i = 0; i < 2; ++i) {
            size_t start = wire_list(a, length, &pos); if (start == SIZE_MAX) { return SIZE_MAX; }
            parts[count++] = replay_slice(data, start, pos - start);
        }
    }
    if (groups) {
        pos = 2;
        if (!wire_lists(a, length, &pos, 4)) { return SIZE_MAX; }
        parts[count++] = replay_slice(data, 0, pos);
    }
    if (!regular) {
        size_t start = pos; ++pos;
        if (!wire_lists(a, length, &pos, 4)) { return SIZE_MAX; }
        parts[count++] = replay_slice(data, start, pos - start);
    }
    if (nrtl_id(id)) {
        size_t start = wire_list(a, length, &pos); if (start == SIZE_MAX) { return SIZE_MAX; }
        parts[count++] = replay_slice(data, start, pos - start);
    }
    *tail = pos; return count;
}
static XLOPER12 *replay_call(FARPROC address, size_t id, double *a, size_t length) {
    typedef XLOPER12 *(WINAPI *two)(double, double);
    typedef XLOPER12 *(WINAPI *three)(double, double, double);
    typedef XLOPER12 *(WINAPI *model3)(XLOPER12 *, double, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *model4)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *model5)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    if (id == 18 && length == 2) { two call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1]); }
    if ((id < 4 || (id >= 19 && id <= 22)) && length == 3) {
        three call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2]);
    }
    static XLOPER12 data[16384];
    for (size_t i = 0; i < length; ++i) { data[i].xltype = xltypeNum; data[i].val.num = a[i]; }
    static XLOPER12 parts[3]; size_t pos = 0; size_t count = replay_parts(id, a, length, data, parts, &pos);
    if (count == SIZE_MAX) { return NULL; }
    if (pos >= length) { return NULL; }
    double t = a[pos++]; static XLOPER12 x; x = replay_slice(data, pos, length - pos);
    if (count == 1) { model3 call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&parts[0], t, &x); }
    if (count == 2) { model4 call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&parts[0], &parts[1], t, &x); }
    model5 call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&parts[0], &parts[1], &parts[2], t, &x);
}
static int equal_bits(double a, double b) {
    uint64_t aa = 0; uint64_t bb = 0; memcpy(&aa, &a, sizeof aa); memcpy(&bb, &b, sizeof bb); return aa == bb;
}
static int replay_equal(const XLOPER12 *out, const double *want, size_t n, int status) {
    if (out == NULL) { return 0; }
    if (status != 0) { return out->xltype == xltypeErr && out->val.err == ((status == 1 || status == 2) ? xlerrNum : xlerrValue); }
    if (out->xltype == xltypeNum) { return n == 1 && equal_bits(out->val.num, want[0]); }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &out->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !equal_bits(cell->val.num, want[i])) { return 0; }
    }
    return 1;
}
typedef struct { unsigned bad, rows, skipped, total, end; unsigned valid[27]; } replay_counts;
static void replay_row(HMODULE dll, char *line, replay_counts *c) {
    static double args[16384]; static double expected[16384];
    char *fields[8]; size_t count = 0; char *token = strtok(line, "\t\r\n");
    while (token != NULL && count < 8) { fields[count++] = token; token = strtok(NULL, "\t\r\n"); }
    if (count != 8 || token != NULL || strcmp(fields[0], "R") != 0) { ++c->bad; return; }
    ++c->total; if (strcmp(fields[1], "f64") != 0) { return; }
    size_t id = (size_t)strtoul(fields[2], NULL, 10);
    if (id >= 27) { ++c->skipped; return; }
    char name[96]; (void)snprintf(name, sizeof name, "xll_%s", wire_names[id]);
    FARPROC address = GetProcAddress(dll, name);
    size_t n = read_hex(fields[4], args); size_t width = read_hex(fields[5], expected);
    int status = (int)strtol(fields[6], NULL, 10); ++c->rows;
    int ok = address != NULL && n != SIZE_MAX && width != SIZE_MAX && replay_equal(replay_call(address, id, args, n), expected, width, status);
    if (!ok) {
        if (c->bad < 10) { (void)fprintf(stderr, "XLL difference: %s case %s status %d\n", name, fields[3], status); }
        ++c->bad; return;
    }
    if (status == 0) { ++c->valid[id]; }
}
static unsigned replay(HMODULE dll, const char *path) {
    if (path == NULL) { return 1; }
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "Missing results: %s\n", path); return 1; }
    static char line[524288]; replay_counts c = {0}; c.end = UINT32_MAX;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { c.end = (unsigned)strtoul(line + 4, NULL, 10); }
        else { replay_row(dll, line, &c); }
    }
    if (ferror(file) != 0 || c.total != c.end) { ++c.bad; }
    (void)fclose(file);
    for (size_t i = 0; i < 27; ++i) { if (c.valid[i] == 0) { (void)fprintf(stderr, "Missing valid replay: rm_activity_%s\n", wire_names[i]); ++c.bad; } }
    (void)printf("XLL replay: %u f64 rows, %u unregistered rows, %u differences\n", c.rows, c.skipped, c.bad); return c.bad;
}
