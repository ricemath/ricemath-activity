/* Included by harness.c so the fixed gate also builds the document checks. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
typedef XLOPER12 *(WINAPI *docs_binary_example)(double, double, double);
static XLOPER12 replay_slice(XLOPER12 *cells_in, size_t start, size_t n);
#define UDF(name, id, shape, help) #id,
static const char *const docs_names[] = {
#include "udf_list.h"
};
#undef UDF
static int docs_line(FILE *file, char *line, size_t capacity_in) {
    if (fgets(line, (int)capacity_in, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_equal(FILE *file, const char *expected, unsigned number) {
    char found[1024] = {0};
    int present = docs_line(file, found, sizeof found);
    if (present && strcmp(found, expected) == 0) { return 1; }
    (void)fprintf(stderr, "XLL document example line %u: expected [%s], found [%s]\n",
                  number, expected, present ? found : "<end of file>");
    return 0;
}
static int docs_number(char *line, size_t length, const char *label, const XLOPER12 *out) {
    if (out == NULL || out->xltype != xltypeNum) {
        (void)fprintf(stderr, "XLL document example: %s did not return a number\n", label);
        return 0;
    }
    (void)snprintf(line, length, "%s = %.12g", label, out->val.num);
    return 1;
}
static int docs_examples(HMODULE dll, char lines[4][256]) {
    typedef XLOPER12 *(WINAPI *wilson_example)(XLOPER12 *, double, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *regular_example)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    docs_binary_example binary_call = NULL;
    wilson_example wilson_call = NULL;
    regular_example regular_call = NULL;
    FARPROC address = GetProcAddress(dll, "xll_margules_gibbs_excess");
    memcpy((void *)&binary_call, (const void *)&address, sizeof binary_call);
    address = GetProcAddress(dll, "xll_wilson_gibbs_excess");
    memcpy((void *)&wilson_call, (const void *)&address, sizeof wilson_call);
    address = GetProcAddress(dll, "xll_regular_gibbs_excess");
    memcpy((void *)&regular_call, (const void *)&address, sizeof regular_call);
    if (binary_call == NULL || wilson_call == NULL || regular_call == NULL) { return 0; }
    if (!docs_number(lines[0], 256, "ACTIVITY.MARGULES_GIBBS_EXCESS(0.7,1.3,0.37)", binary_call(0.7, 1.3, 0.37))) { return 0; }
    XLOPER12 packed[5] = {0};
    for (size_t i = 0; i < 5; ++i) { packed[i].xltype = xltypeNum; }
    packed[0].val.num = 2;
    XLOPER12 lambda = replay_slice(packed, 0, 5);
    XLOPER12 amounts[2] = {0};
    amounts[0].xltype = xltypeNum; amounts[0].val.num = 3;
    amounts[1].xltype = xltypeNum; amounts[1].val.num = 7;
    XLOPER12 x = replay_slice(amounts, 0, 2);
    if (!docs_number(lines[1], 256, "ACTIVITY.WILSON_GIBBS_EXCESS(lambda,300,x)", wilson_call(&lambda, 300, &x))) { return 0; }
    XLOPER12 volumes[2] = {0}; XLOPER12 solubilities[2] = {0};
    for (size_t i = 0; i < 2; ++i) {
        volumes[i].xltype = xltypeNum; volumes[i].val.num = 0.0001;
        solubilities[i].xltype = xltypeNum; solubilities[i].val.num = i == 0 ? 10000 : 20000;
    }
    XLOPER12 v = replay_slice(volumes, 0, 2); XLOPER12 delta = replay_slice(solubilities, 0, 2);
    if (!docs_number(lines[2], 256, "ACTIVITY.REGULAR_GIBBS_EXCESS(v,delta,300,x)", regular_call(&v, &delta, 300, &x))) { return 0; }
    const XLOPER12 *bad = binary_call(0.7, 1.3, -1);
    if (bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], 256, "ACTIVITY.MARGULES_GIBBS_EXCESS(0.7,1.3,-1) = #NUM!");
    return 1;
}
static unsigned docs_table(FILE *file) {
    unsigned documented[sizeof docs_names / sizeof docs_names[0]] = {0};
    int marker = 0; char line[1024];
    while (docs_line(file, line, sizeof line)) {
        for (size_t i = 0; i < sizeof docs_names / sizeof docs_names[0]; ++i) {
            char prefix[128]; (void)snprintf(prefix, sizeof prefix, "| `ACTIVITY.%s(", docs_names[i]);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { marker = 1; break; }
    }
    unsigned bad = 0;
    for (size_t i = 0; i < sizeof docs_names / sizeof docs_names[0]; ++i) {
        if (documented[i] != 1) { (void)fprintf(stderr, "XLL document: ACTIVITY.%s has %u table rows\n", docs_names[i], documented[i]); ++bad; }
    }
    if (!marker) { (void)fprintf(stderr, "XLL document: missing example marker\n"); ++bad; }
    return bad;
}
static unsigned docs_output(FILE *file, HMODULE dll) {
    char lines[4][256] = {{0}};
    if (!docs_examples(dll, lines)) { (void)fprintf(stderr, "XLL document: example call failed\n"); return 1; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    if (!docs_equal(file, "```text", 0)) { return 1; }
    for (unsigned i = 0; i < 4; ++i) {
        if (!docs_equal(file, lines[i], i + 1)) { return 1; }
    }
    return docs_equal(file, "```", 5) ? 0 : 1;
}
static unsigned docs_check(HMODULE dll) {
    const char *path = "docs/excel-xll.md";
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "Missing XLL document: %s\n", path); return 1; }
    unsigned bad = docs_table(file);
    if (bad == 0) { bad += docs_output(file, dll); }
    if (ferror(file)) { ++bad; }
    (void)fclose(file);
    return bad;
}
