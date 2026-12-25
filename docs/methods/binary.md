# Methods: binary.rs

Two-parameter models of a binary liquid. `a12` is `ln gamma_1` at infinite dilution of component 1, `a21` is `ln gamma_2` at infinite dilution of component 2 (no unit). `x1` is the mole fraction of component 1, `x2 = 1 - x1`. All steps run in `f64`. Input checks, in this order: `a12` and `a21` finite; only for van Laar, `a12` and `a21` both 0 or both non-zero with the same sign (else `Error::InvalidInput` named `a21`); `x1` finite with `0 <= x1 <= 1`. Each result must be finite (else `Error::NoValue`).

Derivation used in this file. For a binary mixture `g = gE/(R t)` is a function of `x1`. The amounts-based definition `ln gamma_i = d(n g)/d n_i` gives, for `x2 = 1 - x1`, `ln gamma_1 = g + x2 g'` and `ln gamma_2 = g - x1 g'`, with `g' = dg/dx1`.

## margules_gibbs_excess

Calculates `gE/(R t)` of the Margules two-parameter form. Definition of the model: `gE/(R t) = (x1 x2)(a21 x1 + a12 x2)`. The code does one product and one sum, no branch, no iteration. Range: `0 <= x1 <= 1`. Errors: `InvalidInput` for a non-finite input or `x1` out of range; `NoValue` for a non-finite result.

## margules_ln_gamma

Calculates `[ln gamma_1, ln gamma_2]` from the definition of `gE/(R t)` in the section margules_gibbs_excess.

Starting equation: `g = x1 x2 (a21 x1 + a12 x2)`. With `x2 = 1 - x1` and `p = 2 (a21 - a12)`: `g = x1 x2 (a12 + (a21 - a12) x1)`. Then `g + x2 g' = x2^2 (a12 + p x1)`: expand `g' = x2 (a12 + (a21-a12) x1) - x1 (a12 + (a21-a12) x1) + x1 x2 (a21 - a12)`, and `g + x2 g' = x2^2 (a12 + (a21-a12) x1) + x1 x2 (a21-a12) x2 + ... = x2^2 (a12 + 2 (a21 - a12) x1)`. In the same way `ln gamma_2 = x1^2 (a21 + 2 (a12 - a21) x2)`. The code computes these two closed forms: no branch, no iteration. Errors as in margules_gibbs_excess.

## margules_ln_gamma_dx

Calculates `[d ln gamma_1/d x1, d ln gamma_2/d x1]`. Differentiate the closed forms of margules_ln_gamma with `dx2/dx1 = -1`, `p = 2 (a21 - a12)`, `q = 2 (a12 - a21)`: `d1 = (-2 x2)(a12 + p x1) + x2^2 p` and `d2 = (2 x1)(a21 + q x2) - x1^2 q`. The code computes these two lines. Same input checks and errors as margules_ln_gamma.

## margules_stability

Calculates `D = 1 + x1 d1` with `d1 = d ln gamma_1/d x1` of margules_ln_gamma_dx. Derivation: with Gibbs-Duhem `x1 d1 + x2 d2 = 0`, `d2(g_mix)/d x1^2 = 1/x1 + 1/x2 + d1 - d2 = (1 + x1 d1)/(x1 x2)`. A mixture is stable at `x1` when `D > 0`; `D < 0` is inside the spinodal. Errors as in margules_ln_gamma_dx.

## van_laar_gibbs_excess

Calculates `gE/(R t)` of the van Laar form. Definition of the model: `gE/(R t) = ((a12 a21)(x1 x2)) / d` with `d = a12 x1 + a21 x2`. Branch: when `a12 = a21 = 0` the result is 0. Because the two parameters have the same sign, `d` is not 0 for `0 < x1 < 1`; `NoValue` is returned when the result is not finite. The work of van der Waals-type arguments in the 1910 paper is see-also only; the code uses the equation above.

## van_laar_ln_gamma

Calculates `[ln gamma_1, ln gamma_2]` from the definition in van_laar_gibbs_excess. Derivation: `g = a12 a21 x1 x2 / d`, `g' = a12 a21 (x2 - x1)/d - a12 a21 x1 x2 (a12 - a21)/d^2`. With `u = a21 x2/d`, `w = a12 x1/d` one gets `g + x2 g' = a12 u^2` and `g - x1 g' = a21 w^2`. The code computes `d`, `u`, `w` and then `ln gamma_1 = a12 (u u)`, `ln gamma_2 = a21 (w w)`. Branch: both parameters 0 gives `[0, 0]`.

## van_laar_ln_gamma_dx

Calculates the `x1` derivatives. With `dd = a12 - a21`: `du/dx1 = (-a21 - u dd)/d`, `dw/dx1 = (a12 - w dd)/d` (quotient rule on `u = a21 x2/d`, `w = a12 x1/d`), and `d1 = (2 a12) (u du)`, `d2 = (2 a21) (w dw)`. Both parameters 0 give `[0, 0]`. Same checks and errors as van_laar_ln_gamma.

## van_laar_stability

Calculates `D = 1 + x1 d1` with `d1` of van_laar_ln_gamma_dx. The derivation of the stability form is in margules_stability. `D < 0` is inside the spinodal.
