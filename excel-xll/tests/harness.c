#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_activity.h"

#define UDF(name, id, shape, help) #id,
static const char *const names[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(name, id, shape, help) #shape,
static const char *const shapes[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof names / sizeof names[0]];
static unsigned failures;
static int reject_registration;
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
typedef struct { const char *type; const char *params; } metadata;
static metadata shape_info(const char *shape) {
    if (strcmp(shape, "UB1") == 0 || strcmp(shape, "UB2") == 0) { return (metadata){"QBBBBBB$", "a12,a21,x1,a12_sd,a21_sd,x1_sd"}; }
    if (strcmp(shape, "UDH") == 0) { return (metadata){"QBBBBBB$", "a,z_plus,z_minus,ionic_strength,a_sd,ionic_strength_sd"}; }
    if (strcmp(shape, "UEH") == 0) { return (metadata){"QBBBBBBBB$", "a,ba,z_plus,z_minus,ionic_strength,a_sd,ba_sd,ionic_strength_sd"}; }
    if (strcmp(shape, "UPZ") == 0) { return (metadata){"QBBBBBBBBBBBBBBBB$", "a_phi,beta0,beta1,c_phi,alpha,z_m,z_x,nu_m,nu_x,molality,a_phi_sd,beta0_sd,beta1_sd,c_phi_sd,alpha_sd,molality_sd"}; }
    if (strcmp(shape, "GLEN") == 0) { return (metadata){"QB$", "g"}; }
    if (strcmp(shape, "VERSION") == 0) { return (metadata){"Q$", ""}; }
    switch (shape[0]) {
        case 'B': return (metadata){"QBBB$", "a12,a21,x1"};
        case 'L': return (metadata){"QBB$", "n,g"};
        case 'W': return (metadata){"QQBQ$", "lambda,t,x"};
        case 'Q': return (metadata){"QQQQBQ$", "r,q,tau,t,x"};
        case 'A': return (metadata){"QQQQBQ$", "tau,alpha,alpha_dt,t,x"};
        case 'N': return (metadata){"QQQBQ$", "tau,alpha,t,x"};
        case 'R': return (metadata){"QQQBQ$", "v,delta,t,x"};
        case 'D': return (metadata){"QBBBB$", "a,z_plus,z_minus,ionic_strength"};
        case 'E': return (metadata){"QBBBBB$", "a,ba,z_plus,z_minus,ionic_strength"};
        case 'P': return (metadata){"QBBBBBBBBBB$", "a_phi,beta0,beta1,c_phi,alpha,z_m,z_x,nu_m,nu_x,molality"};
        default: return (metadata){"QQQBQ$", "groups,psi,t,x"};
    }
}
static void registration(int count, XLOPER12 **args) {
    check(text_is(args[6], "ricemath activity")); check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
    unsigned matches = 0;
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        char name[96]; (void)snprintf(name, sizeof name, "ACTIVITY.%s", names[i]);
        if (text_is(args[3], name)) {
            metadata m = shape_info(shapes[i]); check(text_is(args[2], m.type));
            check(count == (int)strlen(m.type) + 8); check(text_is(args[4], m.params)); ++seen[i]; ++matches;
        }
    }
    check(matches == 1);
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR path[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 10 || count > 40) { ++failures; return 1; }
    if (reject_registration) { return 1; }
    registration(count, args); result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
typedef XLOPER12 *(WINAPI *udf)(double, double, double);
typedef int32_t (*core_function)(double, double, double, double *, rm_activity_error_detail *);
static void same_bits(double expected, double found) {
    uint64_t a = 0;
    uint64_t b = 0;
    memcpy(&a, &expected, sizeof a); memcpy(&b, &found, sizeof b);
    check(a == b);
}
static void check_result(const XLOPER12 *out, const double *expected, int width) {
    if (width == 1) { check(out->xltype == xltypeNum); same_bits(expected[0], out->val.num); return; }
    check(out->xltype == xltypeMulti);
    if (out->xltype != xltypeMulti) { return; }
    check(out->val.array.rows == 1 && out->val.array.columns == 2);
    if (out->val.array.rows != 1 || out->val.array.columns != 2 || out->val.array.lparray == NULL) { return; }
    for (size_t j = 0; j < 2; ++j) {
        check(out->val.array.lparray[j].xltype == xltypeNum);
        same_bits(expected[j], out->val.array.lparray[j].val.num);
    }
}
static void test_udf(HMODULE dll, const char *name, core_function core, int width) {
    udf call = NULL;
    FARPROC address = GetProcAddress(dll, name);
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    const double fractions[] = {0, 0.37, 1};
    for (size_t k = 0; k < 3; ++k) {
        double expected[2] = {0};
        check(core(0.7, 1.3, fractions[k], expected, NULL) == 0);
        check_result(call(0.7, 1.3, fractions[k]), expected, width);
    }
    const XLOPER12 *bad = call(0.7, 1.3, -1);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum);
}
static void test_functions(HMODULE dll) {
    test_udf(dll, "xll_margules_ln_gamma", rm_activity_margules_ln_gamma, 2);
    test_udf(dll, "xll_margules_gibbs_excess", rm_activity_margules_gibbs_excess, 1);
    test_udf(dll, "xll_van_laar_ln_gamma", rm_activity_van_laar_ln_gamma, 2);
    test_udf(dll, "xll_van_laar_gibbs_excess", rm_activity_van_laar_gibbs_excess, 1);
}
static void test_manager(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *manager)(const XLOPER12 *);
    manager info = NULL;
    FARPROC address = GetProcAddress(dll, "xlAddInManagerInfo12");
    memcpy((void *)&info, (const void *)&address, sizeof info);
    if (info == NULL) { ++failures; return; }
    XLOPER12 action = {0}; action.xltype = xltypeNum; action.val.num = 1;
    check(text_is(info(&action), "ricemath activity"));
    action.val.num = 2;
    check(info(&action)->xltype == xltypeErr);
    check(info(NULL)->xltype == xltypeErr);
}
#include "replay.h"
#include "docs.h"
#include "electrolyte.h"
#include "derivatives.h"
#include "uncertain.h"
#include "language_gaps.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *lifecycle)(void);
    lifecycle open_addin = NULL;
    lifecycle close_addin = NULL;
    FARPROC address = GetProcAddress(dll, "xlAutoOpen");
    memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin);
    address = GetProcAddress(dll, "xlAutoClose");
    memcpy((void *)&close_addin, (const void *)&address, sizeof close_addin);
    if (open_addin == NULL || close_addin == NULL) { return 1; }
    reject_registration = 1; check(open_addin() == 0); reject_registration = 0;
    check(open_addin() == 1);
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) { check(seen[i] == 1); }
    test_functions(dll);
    failures += replay(dll, argc > 2 ? argv[2] : NULL);
    failures += docs_check(dll);
    failures += electrolyte_check(dll);
    failures += derivatives_check(dll);
    failures += uncertain_check(dll);
    failures += language_gaps_check(dll);
    test_manager(dll);
    check(close_addin() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
