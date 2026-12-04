#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_activity.h"

static excel_callback callback;
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(fn, count, args, out);
}
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[2];
static XLOPER12 *binary_result(int32_t code, const double *values, int width) {
    int32_t kind = rm_activity_error_kind(code);
    if (code != RM_ACTIVITY_OK) {
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_ACTIVITY_INVALID_INPUT || kind == RM_ACTIVITY_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (width == 1) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        for (size_t i = 0; i < 2; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells;
        result.val.array.rows = 1; result.val.array.columns = 2;
    }
    return &result;
}
#define UDF(name, id, shape, help) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1); \
XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1) { \
    double values[2] = {0}; \
    int32_t code = rm_activity_##name(a12, a21, x1, values, NULL); \
    return binary_result(code, values, shape); \
}
#include "udf_list.h"
#undef UDF
static void text_operand(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = 0;
    while (n < 255 && text[n] != '\0') { buffer[n + 1] = (unsigned char)text[n]; ++n; }
    buffer[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *help) {
    int van_laar = strstr(procedure, "van_laar") != NULL;
    const char *first = van_laar ? "Dimensionless finite logarithm; both parameters zero or nonzero with the same sign." : "Dimensionless finite infinite-dilution logarithm of component 1.";
    const char *second = van_laar ? first : "Dimensionless finite infinite-dilution logarithm of component 2.";
    const char *const texts[] = {procedure, "QBBB$", name, "a12,a21,x1", "", "ricemath activity", "", "", help,
        first, second,
        "Dimensionless finite mole fraction of component 1 in [0, 1]."};
    XLOPER12 operands[13] = {0};
    XLOPER12 *args[13];
    XLOPER12 registration = {0};
    XCHAR buffers[12][256] = {{0}};
    args[0] = module;
    for (size_t i = 0; i < 12; ++i) { text_operand(&operands[i + 1], buffers[i], texts[i]); args[i + 1] = &operands[i + 1]; }
    args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    int rc = Excel12v(xlfRegister, &registration, 13, args);
    return rc == xlretSuccess && registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok = register_udf(&module, "xll_" #name, "ACTIVITY." #id, help) && ok;
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module};
    (void)Excel12v(xlFree, NULL, 1, args);
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR title[] = {17, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'a', 'c', 't', 'i', 'v', 'i', 't', 'y'};
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) ||
        (action->xltype == xltypeInt && action->val.w == 1))) { result.xltype = xltypeStr; result.val.str = title; }
    return &result;
}
