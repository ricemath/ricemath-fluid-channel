#include "ricemath_fluidchannel.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    const rm_fluidchannel_section trap = {0, 2, 1.5, 0, RM_FLUIDCHANNEL_SECTION_TRAPEZOIDAL};
    const rm_fluidchannel_section critical = {2, 0, 0, 0, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
    const rm_fluidchannel_section rectangle = {3, 0, 0, 0, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
    const rm_fluidchannel_reach reach = {1, 0.013, 0.001, 1, 9.80665};
    const rm_fluidchannel_culvert culvert = {1.2, 0, 0, 30, 0.013, 0.5, RM_FLUIDCHANNEL_BARREL_CIRCULAR};
    const rm_fluidchannel_section_f32 trap_f32 = {0, 2, 1.5f, 0, RM_FLUIDCHANNEL_SECTION_TRAPEZOIDAL};
    rm_fluidchannel_error_detail d;
    double out = 0;
    float out_f32 = 0;
    int32_t code;

    if (rm_fluidchannel_flow_area(&trap, 1, &out, NULL) != 0) {
        return 1;
    }
    printf("flow_area: %.15g\n", out);
    if (rm_fluidchannel_critical_depth(&critical, 8, 8, &out, NULL) != 0) {
        return 1;
    }
    printf("critical_depth: %.15g\n", out);
    if (rm_fluidchannel_normal_depth(&rectangle, 1, 0.013, 0.001, 1, &out, NULL) != 0) {
        return 1;
    }
    printf("normal_depth: %.15g\n", out);
    if (rm_fluidchannel_standard_step_depth(&rectangle, &reach, 1, 10, &out, NULL) != 0) {
        return 1;
    }
    printf("standard_step_depth: %.15g\n", out);
    if (rm_fluidchannel_culvert_full_flow_loss(&culvert, 2, 1, 9.81, &out, NULL) != 0) {
        return 1;
    }
    printf("culvert_full_flow_loss: %.15g\n", out);
    if (rm_fluidchannel_flow_area_f32(&trap_f32, 1, &out_f32, NULL) != 0) {
        return 1;
    }
    printf("flow_area_f32: %.6g\n", (double)out_f32);
    code = rm_fluidchannel_standard_step_depth(&rectangle, &reach, 1, -10, &out, &d);
    printf("standard_step_depth error: code=%" PRId32 " kind=%" PRId32 " %s position=%" PRId32 " field=%s\n",
           code, rm_fluidchannel_error_kind(code), rm_fluidchannel_error_kind_name(code),
           code / 256 - 1, d.field);
    return 0;
}
