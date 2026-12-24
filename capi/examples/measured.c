/* Plain call and measured call side by side. Build as the example of docs/c-api.md. */
#include "ricemath_fluid_network_uncertain.h"
#include <stdio.h>

int main(void)
{
    double plain = 0.0;
    rm_measured_out out;
    rm_measured q;
    rm_measured diameter;
    rm_measured viscosity;
    q.value = 0.05;
    q.std_dev = 0.0005;
    diameter.value = 0.2;
    diameter.std_dev = 0.002;
    viscosity.value = 1e-6;
    viscosity.std_dev = 1e-8;
    if (rm_fluidnetwork_reynolds(q.value, diameter.value, viscosity.value, &plain, NULL) != 0) {
        return 1;
    }
    if (rm_fluid_network_reynolds_u(q, diameter, viscosity, &out, NULL) != 0) {
        return 1;
    }
    printf("plain  %.6e\n", plain);
    printf("value  %.6e\n", out.value);
    printf("sd     %.3e\n", out.std_dev);
    printf("note   %s\n", rm_fluid_network_note_text(out.note));
    return 0;
}
