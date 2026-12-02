#include "ricemath_activity.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    const double a[] = {0, -0.3, 0.2, 0};
    const double b[] = {0, -150, -420, 0};
    const double x[] = {0.4, 0.6};
    const double v[] = {1e-4, 2e-4};
    const double delta[] = {20000, 15000};
    const rm_activity_interaction lambda = {2, a, 4, b, 4, NULL, 0, NULL, 0};
    const rm_activity_regular regular = {v, 2, delta, 2};
    const float af[] = {0, -0.3F, 0.2F, 0};
    const float bf[] = {0, -150, -420, 0};
    const float xf[] = {0.4F, 0.6F};
    const rm_activity_interaction_f32 lf = {2, af, 4, bf, 4, NULL, 0, NULL, 0};
    double work[2] = {0};
    double out[2] = {0};
    double ge = 0;
    float gef = 0;
    rm_activity_error_detail d;
    int32_t code;

    if (rm_activity_wilson_ln_gamma(&lambda, 350, x, 2, work, 2, out, 2, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("wilson ln_gamma: %.15g %.15g\n", out[0], out[1]);
    if (rm_activity_wilson_gibbs_excess(&lambda, 350, x, 2, &ge, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("wilson gibbs_excess: %.15g\n", ge);
    if (rm_activity_margules_ln_gamma(1.2, 0.8, 0.3, out, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("margules ln_gamma: %.15g %.15g\n", out[0], out[1]);
    if (rm_activity_regular_ln_gamma(&regular, 300, x, 2, out, 2, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("regular ln_gamma: %.15g %.15g\n", out[0], out[1]);
    if (rm_activity_wilson_gibbs_excess_f32(&lf, 350, xf, 2, &gef, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("wilson gibbs_excess_f32: %.6g\n", (double)gef);
    code = rm_activity_wilson_ln_gamma(&lambda, 0, x, 2, work, 2, out, 2, &d);
    (void)printf("error: %" PRId32 " kind=%" PRId32 " %s position=%" PRId32 " field=%s\n",
                 code, rm_activity_error_kind(code),
                 rm_activity_error_kind_name(rm_activity_error_kind(code)), code / 256 - 1, d.field);
    return code == 513 ? EXIT_SUCCESS : EXIT_FAILURE;
}
