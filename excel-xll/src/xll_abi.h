#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This ABI supports 64-bit Windows only.
#endif
/* Own declarations from public Excel C API interface facts; no SDK used.
 * The largest union member occupies 24 bytes on Win64. A 4-byte type tag
 * follows at offset 24; 8-byte alignment rounds the complete object to 32.
 */
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
} XLOPER12;
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 tag");
#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeInt 0x0800U
#define xlerrValue 15
#define xlerrNA 42
#define xlerrNum 36
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree (xlSpecial | 0)
#define xlCoerce (xlSpecial | 2)
#define xlGetName (xlSpecial | 9)
#define xlfRegister 149
typedef int (WINAPI *excel_callback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
