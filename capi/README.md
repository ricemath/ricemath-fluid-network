# C library: capi/

The C ABI of ricemath-fluid-network. The full page is `docs/c-api.md`. The headers are in `capi/include/`.
`ricemath_fluidnetwork_forms.h` and `capi/src/forms.rs` are written by `python3 -I tools/gen_capi_forms.py` from `docs/number-forms.tsv`; never edit them by hand.

## Number types

Each function with real numbers has up to four forms. The plain form takes `double`. The other forms add an ending to the name.

| Form | Name | Takes | Gives |
|---|---|---|---|
| `double` | `rm_fluidnetwork_NAME` | `double` | `double` |
| `float` | `rm_fluidnetwork_NAME_f32` | `float` | `float` |
| ratio | `rm_fluidnetwork_NAME_ratio` | `rm_ratio` | `rm_ratio` |
| integer | `rm_fluidnetwork_NAME_i64` | `int64_t` | `rm_ratio` |

`rm_ratio` is `struct rm_ratio { int64_t num; int64_t den; }` and means `num / den`. It is in `ricemath_fluidnetwork_forms.h`, which includes the plain header.

The ratio and integer forms round each ratio one time to `double` and run the plain function. They give the exact value of the `double` result. A result that does not fit in an `rm_ratio` is an error of kind `NO_VALUE`, and the output does not change. A denominator of 0 is an error of kind `INVALID_INPUT`. An integer that `double` cannot hold, such as 2^53 + 1, is an error of kind `INVALID_INPUT`; it is not rounded.

The integer form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. A call of a plain form with such an integer loses the low digits. The integer form refuses it. An `int32_t` goes into the integer form with no loss.

```c
#include <stdio.h>
#include "ricemath_fluidnetwork_forms.h"

int main(void) {
    float f = 0;
    double d = 0;
    rm_ratio r = {0, 0};
    rm_ratio q = {1, 100}, diameter = {1, 5}, viscosity = {1, 1000000};
    rm_fluidnetwork_reynolds_f32(0.01f, 0.2f, 1e-6f, &f, NULL);      /* 63661.9766 */
    rm_fluidnetwork_reynolds(0.01, 0.2, 1e-6, &d, NULL);             /* 63661.977236758139 */
    rm_fluidnetwork_reynolds_ratio(q, diameter, viscosity, &r, NULL); /* 8749635527378325/137438953472 */
    rm_fluidnetwork_reynolds_i64(1, 1, 1, &r, NULL);                  /* 5734161139222659/4503599627370496 */
    printf("%d\n", rm_fluidnetwork_reynolds_i64(9007199254740993LL, 1, 1, &r, NULL)); /* 257: INVALID_INPUT */
    return 0;
}
```

The functions with no ratio and integer form take a list, a structure, an array or a code beside the numbers. The binding of each carries them by pointer, and a form with exact numbers needs a converted copy that the library would have to allocate. These functions keep the plain and `_f32` forms only:
`pipe_loss`, `event_step` (a code beside the numbers); `tank_volume`, `tank_step`, `tank_fill_time`, `tank_event_time_lin` (a tank structure);
`pump_gain`, `pump_flow_at_head` (an array); `node_mix`, `tank_fifo_outflow`, `tank_lifo_outflow`, `pattern_factor`,
`curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step`, `curve_tank_event_time_lin` (a list).
The functions with no real number, or with a model, a text or a table as input, have no such form in any language.
