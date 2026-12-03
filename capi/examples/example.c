/* Example of docs/c-api.md: typical calls and one failed call. C99, standard library only. */
#include <stdio.h>

#include "ricemath_fluidnetwork.h"

int main(void)
{
    double out2[2] = {0.0, 0.0};
    double out1 = 0.0;
    float outf = 0.0F;
    RmFluidnetworkErrorDetail detail;
    int32_t code;

    code = rm_fluidnetwork_hazen_williams_loss(0.05, 100.0, 0.2, 130.0, &out2, NULL);
    printf("hazen_williams_loss: code %d loss %.15g slope %.15g\n", (int)code, out2[0], out2[1]);
    code = rm_fluidnetwork_reynolds(0.05, 0.2, 1.0e-6, &out1, NULL);
    printf("reynolds: code %d value %.15g\n", (int)code, out1);
    code = rm_fluidnetwork_emitter_flow(0.5, 0.5, 20.0, &out2, NULL);
    printf("emitter_flow: code %d flow %.15g slope %.15g\n", (int)code, out2[0], out2[1]);
    code = rm_fluidnetwork_pump_curve_one_point(0.1, 50.0, &(double[3]){0.0, 0.0, 0.0}, NULL);
    printf("pump_curve_one_point: code %d\n", (int)code);
    code = rm_fluidnetwork_reynolds_f32(0.05F, 0.2F, 1.0e-6F, &outf, NULL);
    printf("reynolds_f32: code %d value %.6g\n", (int)code, (double)outf);

    code = rm_fluidnetwork_reynolds(0.05, -0.2, 1.0e-6, &out1, &detail);
    printf("failed call: code %d kind %d name %s position %d\n", (int)code,
           (int)rm_fluidnetwork_error_kind(code), rm_fluidnetwork_error_kind_name(code),
           (int)(code / 256 - 1));
    printf("detail: field %s reason %s\n", detail.field, detail.reason);
    return 0;
}
