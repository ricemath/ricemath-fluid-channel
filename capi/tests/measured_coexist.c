/* Header coexistence: this file is compiled as C99 and as C++, with ORDER 1 (the other library header
 * first) and ORDER 2 (the optional uncertainty header first). Both headers define the same
 * guarded measured types; no duplicate definition may occur and the values are interchangeable. */
#ifndef ORDER
#define ORDER 1
#endif
#if ORDER == 1
#include "other_measured.h"
#include "ricemath_fluid_channel_uncertain.h"
#else
#include "ricemath_fluid_channel_uncertain.h"
#include "other_measured.h"
#endif
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

int main(void)
{
    rm_measured a = { 1.5, 0.25 };
    rm_measured_f32 b = { 2.5F, 0.5F };
    rm_measured_out o = { 0.0, 0.0, 0 };
    rm_measured_out_f32 of = { 0.0F, 0.0F, 0 };
    other_measured_check();
    if (sizeof(rm_measured) != 2 * sizeof(double) || sizeof(rm_measured_f32) != 2 * sizeof(float)) {
        return 1;
    }
    if (offsetof(rm_measured_out, note) != 2 * sizeof(double) || offsetof(rm_measured_out_f32, note) != 2 * sizeof(float)) {
        return 1;
    }
    if (rm_fluidchannel_rectangular_weir_discharge_u(a, a, a, a, &o, NULL) != 0) {
        return 1;
    }
    if (rm_fluidchannel_rectangular_weir_discharge_f32_u(b, b, b, b, &of, NULL) != 0) {
        return 1;
    }
    printf("ok\n");
    return 0;
}
