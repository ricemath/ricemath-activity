# Copyright (c) 2026 Kevin J. Rice
"""Print the same model results and error details as the C example."""

import sys

import ricemath_activity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]
work, out = [0.0, 0.0], [0.0, 0.0]
values = activity.wilson_ln_gamma(interaction, 350, x, work, out)
assert isinstance(values, tuple)
sys.stdout.write(f"wilson ln_gamma: {values[0]:.15g} {values[1]:.15g}\n")
ge = activity.wilson_gibbs_excess(interaction, 350, x)
sys.stdout.write(f"wilson gibbs_excess: {ge:.15g}\n")
values = activity.margules_ln_gamma(1.2, 0.8, 0.3)
assert isinstance(values, tuple)
sys.stdout.write(f"margules ln_gamma: {values[0]:.15g} {values[1]:.15g}\n")
values = activity.regular_ln_gamma([1e-4, 2e-4], [20000, 15000], 300, x, out)
assert isinstance(values, tuple)
sys.stdout.write(f"regular ln_gamma: {values[0]:.15g} {values[1]:.15g}\n")
ge = activity.wilson_gibbs_excess_f32(interaction, 350, x)
sys.stdout.write(f"wilson gibbs_excess_f32: {ge:.6g}\n")
try:
    activity.wilson_ln_gamma(interaction, 0, x, work, out)
except activity.InvalidInputError as error:
    sys.stdout.write(
        f"error: {error.status} kind={int(error.kind)} {error.kind_name} "
        f"position={error.position} field={error.name}\n"
    )
