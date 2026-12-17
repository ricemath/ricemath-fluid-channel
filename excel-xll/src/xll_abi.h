#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t w;
        int32_t err;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest Excel union member contains a 2-byte count and a 16-byte
 * rectangle, aligned to 4: 20 bytes. Pointer alignment rounds this to 24.
 * A 4-byte type follows; 8-byte aggregate alignment rounds 28 to 32. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers required");
_Static_assert(sizeof(XLOPER12) == 32, "Excel value size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *Excel12v)(int, int, XLOPER12 **, XLOPER12 *);
#define TYPE_SECTION "QQB$"
#define TYPE_LOSS "QQBBB$"
#define TYPE_HEAD "QQBBBBB$"
/* Argument lists and Excel type texts of the expansion UDFs (all scalar doubles). */
#define ARGS_E2 double a, double b
#define PASS_E2 a, b
#define TYPE_E2 "QBB$"
#define ARGS_E5 double a, double b, double c, double d, double e
#define PASS_E5 a, b, c, d, e
#define TYPE_E5 "QBBBBB$"
#define ARGS_E6 double a, double b, double c, double d, double e, double f
#define PASS_E6 a, b, c, d, e, f
#define TYPE_E6 "QBBBBBB$"
#define ARGS_E7 double a, double b, double c, double d, double e, double f, double g
#define PASS_E7 a, b, c, d, e, f, g
#define TYPE_E7 "QBBBBBBB$"
#define ARGS_E9 double a, double b, double c, double d, double e, double f, double g, double h, double i
#define PASS_E9 a, b, c, d, e, f, g, h, i
#define TYPE_E9 "QBBBBBBBBB$"
#endif
