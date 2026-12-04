#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interoperability declarations for 64-bit Windows only; no SDK headers. */
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#define XLL_EXPORT __declspec(dllexport)
typedef wchar_t XCHAR;
typedef struct XLOPER12 XLOPER12;
typedef XLOPER12 *XllResult;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* An inline reference has a 2-byte count and four 32-bit bounds: 20 bytes
 * with internal padding. The pointer-aligned union rounds to 24; type adds
 * 4, then trailing padding rounds the whole object to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "64-bit Windows ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial + 2, xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#define PARAM_PAIR3 double a, double b, double c
#define PARAM_PAIR5 double a, double b, double c, double d, double e
#define PARAM_SOLVE XLOPER12 *a, XLOPER12 *b
#define PARAM_COUNTS double a, double b
#define UDF(fn, id, shape, help) XLL_EXPORT XLOPER12 *WINAPI xll_##fn(PARAM_##shape);
#include "udf_list.h"
#undef UDF
#endif
