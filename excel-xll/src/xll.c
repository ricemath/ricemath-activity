#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_activity.h"
#include "ricemath_activity_uncertain.h"
static excel_callback callback;
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) { return callback(fn, count, args, out); }
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *cells;
static _Thread_local size_t capacity;
static XLOPER12 *binary_result(int32_t code, const double *values, size_t width) {
    if (code != 0) {
        int32_t kind = rm_activity_error_kind(code); result.xltype = xltypeErr;
        result.val.err = (kind == RM_ACTIVITY_INVALID_INPUT || kind == RM_ACTIVITY_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (width == 0) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        if (width > capacity) {
            XLOPER12 *grown = realloc(cells, width * sizeof *cells);
            if (grown == NULL) { result.xltype = xltypeErr; result.val.err = xlerrValue; return &result; }
            cells = grown; capacity = width;
        }
        for (size_t i = 0; i < width; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)width;
    }
    return &result;
}
typedef struct { double *v; size_t n; } slice;
typedef struct {
    rm_activity_interaction w; rm_activity_nrtl n; rm_activity_uniquac q; rm_activity_regular r; rm_activity_unifac g;
    const double *ad; size_t adn;
    double t; slice x; double *work; size_t wn; double *out; size_t on;
} context;
/* Packed interaction: n, then length + row-major values for a,b,e,f.
 * Packed groups: n,m, then length + values for r,q,main,nu (zero-based main).
 * All slices are coerced with Excel, copied row by row, and released before returning. */
static int integer(double value, size_t *out) {
    if (!(value >= 0 && value <= INT32_MAX)) { return 0; }
    *out = (size_t)value; return (double)*out == value;
}
static int input(XLOPER12 *arg, slice *out) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = (int32_t)xltypeMulti;
    XLOPER12 *args[] = {arg, &type}; if (arg == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = coerced.xltype == xltypeMulti && coerced.val.array.rows >= 0 && coerced.val.array.columns >= 0;
    if (ok) {
        out->n = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        ok = out->n <= INT32_MAX && (out->n == 0 || coerced.val.array.lparray != NULL);
    }
    if (ok) { out->v = calloc(out->n + 1, sizeof(double)); ok = out->v != NULL; }
    for (size_t i = 0; ok && i < out->n; ++i) {
        const XLOPER12 *cell = &coerced.val.array.lparray[i];
        if (cell->xltype == xltypeNum) { out->v[i] = cell->val.num; }
        else if (cell->xltype == xltypeInt) { out->v[i] = cell->val.w; } else { ok = 0; }
    }
    XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); return ok;
}
static int take(slice s, size_t *pos, const double **v, size_t *n) {
    if (*pos >= s.n || !integer(s.v[*pos], n)) { return 0; }
    ++*pos; if (*n > s.n - *pos) { return 0; }
    *v = s.v + *pos; *pos += *n; return 1;
}
static int interaction(slice s, rm_activity_interaction *m) {
    size_t p = 1;
    return s.n > 0 && integer(s.v[0], &m->n) && take(s, &p, &m->a, &m->a_len) && take(s, &p, &m->b, &m->b_len) &&
        take(s, &p, &m->e, &m->e_len) && take(s, &p, &m->f, &m->f_len) && p == s.n;
}
static int groups(slice s, rm_activity_groups *m, size_t **main_values) {
    size_t p = 2; const double *main_input = NULL;
    if (s.n < 2 || !integer(s.v[0], &m->n) || !integer(s.v[1], &m->m)) { return 0; }
    if (!(take(s, &p, &m->r, &m->r_len) && take(s, &p, &m->q, &m->q_len) && take(s, &p, &main_input, &m->main_len) &&
        take(s, &p, &m->nu, &m->nu_len) && p == s.n)) { return 0; }
    *main_values = calloc(m->main_len + 1, sizeof(size_t)); if (*main_values == NULL) { return 0; }
    m->main = *main_values;
    for (size_t i = 0; i < m->main_len; ++i) { if (!integer(main_input[i], &(*main_values)[i])) { return 0; } }
    return 1;
}
static int model(context *c, char kind, slice *s, size_t **main_values) {
    if (kind == 'R') { c->r = (rm_activity_regular){s[0].v, s[0].n, s[1].v, s[1].n}; return 1; }
    if (kind == 'G') { return groups(s[0], &c->g.groups, main_values) && interaction(s[1], &c->g.psi); }
    if (kind == 'Q') { c->q.r = s[0].v; c->q.r_len = s[0].n; c->q.q = s[1].v; c->q.q_len = s[1].n; return interaction(s[2], &c->q.tau); }
    if (!interaction(s[0], &c->w)) { return 0; }
    if (kind == 'A') { c->ad = s[2].v; c->adn = s[2].n; }
    c->n.tau = c->w; c->n.alpha = s[1].v; c->n.alpha_len = s[1].n; return 1;
}
typedef int32_t (*operation)(context *);
static XLOPER12 *evaluate(operation call, char kind, int mode, XLOPER12 **args, size_t count, double t, XLOPER12 *x) {
    context c = {0}; slice s[3] = {{0}}; size_t *main_values = NULL; c.t = t;
    int ok = input(x, &c.x);
    for (size_t i = 0; ok && i < count; ++i) { ok = input(args[i], &s[i]); }
    if (ok) { ok = model(&c, kind, s, &main_values); }
    int scalar = mode == 0 || mode == 4;
    c.on = scalar ? 1 : c.x.n; if (mode == 2) { c.on *= c.x.n; }
    c.wn = c.x.n * (mode >= 3 ? 4 : 2) + 1;
    if (ok && kind == 'G') {
        int32_t status;
        if (mode == 2) { status = rm_activity_unifac_dn_work_len(c.g.groups.r_len, &c.wn, NULL); }
        else if (mode >= 3) { status = rm_activity_unifac_dt_work_len(c.g.groups.r_len, &c.wn, NULL); }
        else { status = rm_activity_unifac_work_len(c.g.groups.n, c.g.groups.r_len, &c.wn, NULL); }
        ok = status == 0;
    }
    ok = ok && c.on <= INT32_MAX && c.wn <= INT32_MAX;
    if (ok) { c.work = calloc(c.wn + 1, sizeof(double)); c.out = calloc(c.on + 1, sizeof(double)); ok = c.work != NULL && c.out != NULL; }
    int32_t code = ok ? call(&c) : RM_ACTIVITY_INVALID_INPUT;
    XLOPER12 *out = binary_result(code, c.out, scalar ? 0 : c.on);
    free(c.work); free(c.out); free(c.x.v); free(main_values);
    for (size_t i = 0; i < count; ++i) { free(s[i].v); } return out;
}
#define BASE(m) &c->m, c->t, c->x.v, c->x.n
#define SCRATCH c->work, c->wn
#define OUTPUT c->out, c->on, NULL
#define CALL_WN(name) rm_activity_##name(BASE(w), SCRATCH, OUTPUT)
#define CALL_WG(name) rm_activity_##name(BASE(w), c->out, NULL)
#define CALL_WH(name) rm_activity_##name(BASE(w), SCRATCH, c->out, NULL)
#define CALL_QH(name) rm_activity_##name(BASE(q), SCRATCH, c->out, NULL)
#define CALL_AT(name) rm_activity_##name(BASE(n), c->ad, c->adn, SCRATCH, OUTPUT)
#define CALL_AH(name) rm_activity_##name(BASE(n), c->ad, c->adn, SCRATCH, c->out, NULL)
#define CALL_NN(name) rm_activity_##name(BASE(n), SCRATCH, OUTPUT)
#define CALL_NG(name) rm_activity_##name(BASE(n), c->out, NULL)
#define CALL_QN(name) rm_activity_##name(BASE(q), SCRATCH, OUTPUT)
#define CALL_QG(name) rm_activity_##name(BASE(q), c->out, NULL)
#define CALL_RN(name) rm_activity_##name(BASE(r), OUTPUT)
#define CALL_RG(name) rm_activity_##name(BASE(r), c->out, NULL)
#define CALL_GN(name) rm_activity_##name(BASE(g), SCRATCH, OUTPUT)
#define CALL_GG(name) rm_activity_##name(BASE(g), SCRATCH, c->out, NULL)
#define VECTOR(name, kind, mode, count, params, ...) \
static int32_t run_##name(context *c) { return CALL_##params(name); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(__VA_ARGS__); \
XLOPER12 *WINAPI xll_##name(__VA_ARGS__) { XLOPER12 *args[] = {a,b,d}; return evaluate(run_##name, kind, mode, args, count, t, x); }
#define SHAPE_WN(name) SHAPE_W(name, 1, WN)
#define SHAPE_WG(name) SHAPE_W(name, 0, WG)
#define SHAPE_WD(name) SHAPE_W(name, 2, WN)
#define SHAPE_WT(name) SHAPE_W(name, 3, WN)
#define SHAPE_WH(name) SHAPE_W(name, 4, WH)
#define SHAPE_W(name, mode, shape) \
static int32_t run_##name(context *c) { return CALL_##shape(name); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double t, XLOPER12 *x); \
XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double t, XLOPER12 *x) { XLOPER12 *args[] = {a}; return evaluate(run_##name, 'W', mode, args, 1, t, x); }
#define PAIR(name, kind, mode, shape) \
static int32_t run_##name(context *c) { return CALL_##shape(name); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double t, XLOPER12 *x); \
XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double t, XLOPER12 *x) { XLOPER12 *args[] = {a,b}; return evaluate(run_##name, kind, mode, args, 2, t, x); }
#define SHAPE_NN(name) PAIR(name, 'N', 1, NN)
#define SHAPE_ND(name) PAIR(name, 'N', 2, NN)
#define SHAPE_NG(name) PAIR(name, 'N', 0, NG)
#define SHAPE_RN(name) PAIR(name, 'R', 1, RN)
#define SHAPE_RD(name) PAIR(name, 'R', 2, RN)
#define SHAPE_RG(name) PAIR(name, 'R', 0, RG)
#define SHAPE_GN(name) PAIR(name, 'G', 1, GN)
#define SHAPE_GD(name) PAIR(name, 'G', 2, GN)
#define SHAPE_GT(name) PAIR(name, 'G', 3, GN)
#define SHAPE_GH(name) PAIR(name, 'G', 4, GG)
#define SHAPE_GG(name) PAIR(name, 'G', 0, GG)
#define SHAPE_QN(name) VECTOR(name, 'Q', 1, 3, QN, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_QD(name) VECTOR(name, 'Q', 2, 3, QN, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_QG(name) VECTOR(name, 'Q', 0, 3, QG, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_QT(name) VECTOR(name, 'Q', 3, 3, QN, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_QH(name) VECTOR(name, 'Q', 4, 3, QH, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_AT(name) VECTOR(name, 'A', 3, 3, AT, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define SHAPE_AH(name) VECTOR(name, 'A', 4, 3, AH, XLOPER12 *a, XLOPER12 *b, XLOPER12 *d, double t, XLOPER12 *x)
#define BINARY(name, width) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1); \
XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1) { double v[2] = {0}; int32_t code = rm_activity_##name(a12,a21,x1,v,NULL); return binary_result(code,v,width); }
#define SHAPE_B1(name) BINARY(name, 0)
#define SHAPE_B2(name) BINARY(name, 2)
#define SHAPE_LEN(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double g); \
XLOPER12 *WINAPI xll_##name(double n, double g) { size_t nn = 0; size_t gg = 0; size_t v = 0; \
int32_t code = integer(n,&nn) && integer(g,&gg) ? rm_activity_##name(nn,gg,&v,NULL) : RM_ACTIVITY_INVALID_INPUT; double value = (double)v; return binary_result(code,&value,0); }
#define SHAPE_DH(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double zp, double zm, double i); \
XLOPER12 *WINAPI xll_##name(double a, double zp, double zm, double i) { double v = 0; int32_t code = rm_activity_##name(a,zp,zm,i,&v,NULL); return binary_result(code,&v,0); }
#define SHAPE_EH(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double ba, double zp, double zm, double i); \
XLOPER12 *WINAPI xll_##name(double a, double ba, double zp, double zm, double i) { double v = 0; int32_t code = rm_activity_##name(a,ba,zp,zm,i,&v,NULL); return binary_result(code,&v,0); }
#define SHAPE_PZ(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a_phi, double b0, double b1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double m); \
XLOPER12 *WINAPI xll_##name(double a_phi, double b0, double b1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double m) { double v = 0; \
int32_t code = rm_activity_##name(a_phi,b0,b1,c_phi,alpha,z_m,z_x,nu_m,nu_x,m,&v,NULL); return binary_result(code,&v,0); }
static void text_operand(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = 0;
    while (n < 255 && text[n] != '\0') { buffer[n + 1] = (unsigned char)text[n]; ++n; }
    buffer[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = buffer;
}
static _Thread_local XLOPER12 uncertain_cells[6];
static _Thread_local XCHAR uncertain_notes[2][256];
/* Rows of value, std_dev, note. An unavailable output has #N/A twice and the reason as the note. */
static XLOPER12 *uncertain_result(int32_t code, const rm_measured_out *o, size_t outputs) {
    if (code != 0) { const double none = 0; return binary_result(code, &none, 0); }
    for (size_t i = 0; i < outputs; ++i) {
        XLOPER12 *row = &uncertain_cells[3 * i]; char text[256] = {0}; int32_t kind = o[i].note & 255;
        if (kind == RM_ACTIVITY_NOTE_UNAVAILABLE) {
            for (size_t j = 0; j < 2; ++j) { row[j].xltype = xltypeErr; row[j].val.err = xlerrNA; }
            (void)snprintf(text, sizeof text, "%s", rm_activity_note_text(o[i].note));
        } else {
            row[0].xltype = xltypeNum; row[0].val.num = o[i].value; row[1].xltype = xltypeNum; row[1].val.num = o[i].std_dev;
            if (kind == RM_ACTIVITY_NOTE_NEAR_LIMIT) {
                (void)snprintf(text, sizeof text, "near_limit: input %d is within 2 standard deviations of its limit", (int)(o[i].note >> 8));
            }
        }
        text_operand(&row[2], uncertain_notes[i], text);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = uncertain_cells;
    result.val.array.rows = (int32_t)outputs; result.val.array.columns = 3;
    return &result;
}
#define UBIN(name, outputs) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1, double sa, double sb, double sx); \
XLOPER12 *WINAPI xll_##name(double a12, double a21, double x1, double sa, double sb, double sx) { rm_measured_out o[outputs] = {{0}}; \
int32_t code = rm_activity_##name((rm_measured){a12, sa}, (rm_measured){a21, sb}, (rm_measured){x1, sx}, o, NULL); return uncertain_result(code, o, outputs); }
#define SHAPE_UB1(name) UBIN(name, 1)
#define SHAPE_UB2(name) UBIN(name, 2)
#define SHAPE_UDH(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double zp, double zm, double i, double sa, double si); \
XLOPER12 *WINAPI xll_##name(double a, double zp, double zm, double i, double sa, double si) { rm_measured_out o[1] = {{0}}; \
int32_t code = rm_activity_##name((rm_measured){a, sa}, zp, zm, (rm_measured){i, si}, o, NULL); return uncertain_result(code, o, 1); }
#define SHAPE_UEH(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double ba, double zp, double zm, double i, double sa, double sba, double si); \
XLOPER12 *WINAPI xll_##name(double a, double ba, double zp, double zm, double i, double sa, double sba, double si) { rm_measured_out o[1] = {{0}}; \
int32_t code = rm_activity_##name((rm_measured){a, sa}, (rm_measured){ba, sba}, zp, zm, (rm_measured){i, si}, o, NULL); return uncertain_result(code, o, 1); }
#define SHAPE_UPZ(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a_phi, double b0, double b1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double m, \
double s_a, double s_b0, double s_b1, double s_c, double s_alpha, double s_m); \
XLOPER12 *WINAPI xll_##name(double a_phi, double b0, double b1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double m, \
double s_a, double s_b0, double s_b1, double s_c, double s_alpha, double s_m) { rm_measured_out o[1] = {{0}}; \
int32_t code = rm_activity_##name((rm_measured){a_phi, s_a}, (rm_measured){b0, s_b0}, (rm_measured){b1, s_b1}, (rm_measured){c_phi, s_c}, (rm_measured){alpha, s_alpha}, \
z_m, z_x, nu_m, nu_x, (rm_measured){m, s_m}, o, NULL); return uncertain_result(code, o, 1); }
#define SHAPE_GLEN(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double g); \
XLOPER12 *WINAPI xll_##name(double g) { size_t gg = 0; size_t v = 0; \
int32_t code = integer(g,&gg) ? rm_activity_##name(gg,&v,NULL) : RM_ACTIVITY_INVALID_INPUT; \
double value = (double)v; return binary_result(code,&value,0); }
#define SHAPE_VERSION(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(void); \
XLOPER12 *WINAPI xll_##name(void) { static _Thread_local XCHAR text[256]; \
text_operand(&result, text, rm_activity_##name()); return &result; }
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_DH "QBBBB$"
#define PARAM_DH "a,z_plus,z_minus,ionic_strength"
#define TYPE_EH "QBBBBB$"
#define PARAM_EH "a,ba,z_plus,z_minus,ionic_strength"
#define TYPE_PZ "QBBBBBBBBBB$"
#define PARAM_PZ "a_phi,beta0,beta1,c_phi,alpha,z_m,z_x,nu_m,nu_x,molality"
#define TYPE_B1 "QBBB$"
#define PARAM_B1 "a12,a21,x1"
#define TYPE_B2 "QBBB$"
#define PARAM_B2 "a12,a21,x1"
#define TYPE_UB1 "QBBBBBB$"
#define PARAM_UB1 "a12,a21,x1,a12_sd,a21_sd,x1_sd"
#define TYPE_UB2 "QBBBBBB$"
#define PARAM_UB2 "a12,a21,x1,a12_sd,a21_sd,x1_sd"
#define TYPE_UDH "QBBBBBB$"
#define PARAM_UDH "a,z_plus,z_minus,ionic_strength,a_sd,ionic_strength_sd"
#define TYPE_UEH "QBBBBBBBB$"
#define PARAM_UEH "a,ba,z_plus,z_minus,ionic_strength,a_sd,ba_sd,ionic_strength_sd"
#define TYPE_UPZ "QBBBBBBBBBBBBBBBB$"
#define PARAM_UPZ "a_phi,beta0,beta1,c_phi,alpha,z_m,z_x,nu_m,nu_x,molality,a_phi_sd,beta0_sd,beta1_sd,c_phi_sd,alpha_sd,molality_sd"
#define TYPE_GLEN "QB$"
#define PARAM_GLEN "g"
#define TYPE_VERSION "Q$"
#define PARAM_VERSION ""
#define TYPE_GD "QQQBQ$"
#define PARAM_GD "groups,psi,t,x"
#define TYPE_GT "QQQBQ$"
#define PARAM_GT "groups,psi,t,x"
#define TYPE_GH "QQQBQ$"
#define PARAM_GH "groups,psi,t,x"
#define TYPE_LEN "QBB$"
#define PARAM_LEN "n,g"
#define TYPE_WN "QQBQ$"
#define PARAM_WN "lambda,t,x"
#define TYPE_WG "QQBQ$"
#define PARAM_WG "lambda,t,x"
#define TYPE_WD "QQBQ$"
#define PARAM_WD "lambda,t,x"
#define TYPE_WT "QQBQ$"
#define PARAM_WT "lambda,t,x"
#define TYPE_WH "QQBQ$"
#define PARAM_WH "lambda,t,x"
#define TYPE_QT "QQQQBQ$"
#define PARAM_QT "r,q,tau,t,x"
#define TYPE_QH "QQQQBQ$"
#define PARAM_QH "r,q,tau,t,x"
#define TYPE_AT "QQQQBQ$"
#define PARAM_AT "tau,alpha,alpha_dt,t,x"
#define TYPE_AH "QQQQBQ$"
#define PARAM_AH "tau,alpha,alpha_dt,t,x"
#define TYPE_NN "QQQBQ$"
#define PARAM_NN "tau,alpha,t,x"
#define TYPE_ND "QQQBQ$"
#define PARAM_ND "tau,alpha,t,x"
#define TYPE_NG "QQQBQ$"
#define PARAM_NG "tau,alpha,t,x"
#define TYPE_RN "QQQBQ$"
#define PARAM_RN "v,delta,t,x"
#define TYPE_RD "QQQBQ$"
#define PARAM_RD "v,delta,t,x"
#define TYPE_RG "QQQBQ$"
#define PARAM_RG "v,delta,t,x"
#define TYPE_GN "QQQBQ$"
#define PARAM_GN "groups,psi,t,x"
#define TYPE_GG "QQQBQ$"
#define PARAM_GG "groups,psi,t,x"
#define TYPE_QN "QQQQBQ$"
#define PARAM_QN "r,q,tau,t,x"
#define TYPE_QD "QQQQBQ$"
#define PARAM_QD "r,q,tau,t,x"
#define TYPE_QG "QQQQBQ$"
#define PARAM_QG "r,q,tau,t,x"
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *type, const char *parameters, const char *help) {
    const char *const texts[] = {procedure, type, name, parameters, "", "ricemath activity", "", "", help};
    XLOPER12 operands[32] = {0}; XLOPER12 *args[32] = {0}; XLOPER12 registration = {0}; XCHAR buffers[31][256] = {{0}};
    size_t length = strlen(type); if (length < 2 || length > 24) { return 0; }
    int count = (int)length + 8; args[0] = module;
    for (int i = 0; i < count - 1; ++i) { text_operand(&operands[i + 1], buffers[i], i < 9 ? texts[i] : help); args[i + 1] = &operands[i + 1]; }
    args[5] = &operands[5]; args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    return Excel12v(xlfRegister, &registration, count, args) == xlretSuccess && registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok = register_udf(&module, "xll_" #name, "ACTIVITY." #id, TYPE_##shape, PARAM_##shape, help) & ok;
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
