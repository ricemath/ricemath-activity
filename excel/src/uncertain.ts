import { call, engine, errorCell } from "./engine.ts";

type Cells = unknown[][];
interface Measured {
  readonly value: number;
  readonly stdDev: number;
}
interface Result {
  readonly warnings: readonly string[];
  readonly unavailable: Readonly<Record<string, string>>;
}
/** An empty standard deviation cell counts as 0. */
function measured(value: number, std: unknown): Measured {
  return { value, stdDev: typeof std === "number" ? std : 0 };
}
/** Rows value, std_dev, note; an unavailable output has #N/A twice and the reason as the note. */
function table<T extends Result>(result: T, field: keyof T & string): Cells {
  const raw = result[field] as Measured | readonly (Measured | null)[];
  const list = Array.isArray(raw) ? (raw as readonly (Measured | null)[]) : [raw as Measured];
  const note = result.warnings.join("; ");
  return list.map((o, i) => {
    if (o) return [o.value, o.stdDev, note];
    const reason = result.unavailable[`${field}[${String(i)}]`] ?? "unavailable";
    return [errorCell("#N/A", reason), errorCell("#N/A", reason), reason];
  });
}

/** Margules activity logarithms with standard deviations.
 * @customfunction MARGULES_LN_GAMMA_U
 * @param a12 Finite dimensionless logarithm of component 1.
 * @param a21 Finite dimensionless logarithm of component 2.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns Rows: value, std_dev, note for ln gamma_1 and ln gamma_2. A refused call shows the error with the reason. */
export function margules_ln_gamma_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.margulesLnGamma({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Margules excess Gibbs energy with a standard deviation.
 * @customfunction MARGULES_GIBBS_EXCESS_U
 * @param a12 Finite dimensionless logarithm of component 1.
 * @param a21 Finite dimensionless logarithm of component 2.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of gE / (R t). A refused call shows the error with the reason. */
export function margules_gibbs_excess_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.margulesGibbsExcess({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "gibbs_excess",
    ),
  );
}
/** Van Laar activity logarithms with standard deviations.
 * @customfunction VAN_LAAR_LN_GAMMA_U
 * @param a12 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns Rows: value, std_dev, note for ln gamma_1 and ln gamma_2. A refused call shows the error with the reason. */
export function van_laar_ln_gamma_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.vanLaarLnGamma({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Van Laar excess Gibbs energy with a standard deviation.
 * @customfunction VAN_LAAR_GIBBS_EXCESS_U
 * @param a12 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of gE / (R t). A refused call shows the error with the reason. */
export function van_laar_gibbs_excess_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.vanLaarGibbsExcess({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "gibbs_excess",
    ),
  );
}
/** Margules binary composition derivatives with standard deviations.
 * @customfunction MARGULES_LN_GAMMA_DX_U
 * @param a12 Finite dimensionless logarithm of component 1.
 * @param a21 Finite dimensionless logarithm of component 2.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns Rows: value, std_dev, note for d(ln gamma_i)/dx1. A refused call shows the error with the reason. */
export function margules_ln_gamma_dx_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.margulesLnGammaDx({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "derivatives",
    ),
  );
}
/** Margules stability with a standard deviation.
 * @customfunction MARGULES_STABILITY_U
 * @param a12 Finite dimensionless logarithm of component 1.
 * @param a21 Finite dimensionless logarithm of component 2.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of the stability. A refused call shows the error with the reason. */
export function margules_stability_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.margulesStability({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "stability",
    ),
  );
}
/** Van Laar binary composition derivatives with standard deviations.
 * @customfunction VAN_LAAR_LN_GAMMA_DX_U
 * @param a12 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns Rows: value, std_dev, note for d(ln gamma_i)/dx1. A refused call shows the error with the reason. */
export function van_laar_ln_gamma_dx_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.vanLaarLnGammaDx({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "derivatives",
    ),
  );
}
/** Van Laar stability with a standard deviation.
 * @customfunction VAN_LAAR_STABILITY_U
 * @param a12 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Finite dimensionless logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Finite dimensionless mole fraction of component 1 in [0, 1].
 * @param a12_sd Standard deviation of a12, same unit; an empty cell counts as 0.
 * @param a21_sd Standard deviation of a21, same unit; an empty cell counts as 0.
 * @param x1_sd Standard deviation of x1, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of the stability. A refused call shows the error with the reason. */
export function van_laar_stability_u(
  a12: number,
  a21: number,
  x1: number,
  a12_sd: number,
  a21_sd: number,
  x1_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.vanLaarStability({
        a12: measured(a12, a12_sd),
        a21: measured(a21, a21_sd),
        x1: measured(x1, x1_sd),
      }),
      "stability",
    ),
  );
}
/** Debye-Hueckel limiting-law ln gamma with a standard deviation.
 * @customfunction DHLL_LN_GAMMA_U
 * @param a Finite positive ion-size parameter, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more (exact).
 * @param z_minus Whole size of the anion charge, 1 or more (exact).
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @param a_sd Standard deviation of a, same unit; an empty cell counts as 0.
 * @param ionic_strength_sd Standard deviation of ionic_strength, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of ln gamma. A refused call shows the error with the reason. */
export function dhll_ln_gamma_u(
  a: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
  a_sd: number,
  ionic_strength_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.dhllLnGamma({
        a: measured(a, a_sd),
        z_plus,
        z_minus,
        ionic_strength: measured(ionic_strength, ionic_strength_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Extended Debye-Hueckel ln gamma with a standard deviation.
 * @customfunction EDH_LN_GAMMA_U
 * @param a Finite positive ion-size parameter, (kg/mol)^(1/2).
 * @param ba Finite nonnegative ion-size coefficient, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more (exact).
 * @param z_minus Whole size of the anion charge, 1 or more (exact).
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @param a_sd Standard deviation of a, same unit; an empty cell counts as 0.
 * @param ba_sd Standard deviation of ba, same unit; an empty cell counts as 0.
 * @param ionic_strength_sd Standard deviation of ionic_strength, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of ln gamma. A refused call shows the error with the reason. */
export function edh_ln_gamma_u(
  a: number,
  ba: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
  a_sd: number,
  ba_sd: number,
  ionic_strength_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.edhLnGamma({
        a: measured(a, a_sd),
        ba: measured(ba, ba_sd),
        z_plus,
        z_minus,
        ionic_strength: measured(ionic_strength, ionic_strength_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Davies ln gamma with a standard deviation.
 * @customfunction DAVIES_LN_GAMMA_U
 * @param a Finite positive ion-size parameter, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more (exact).
 * @param z_minus Whole size of the anion charge, 1 or more (exact).
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @param a_sd Standard deviation of a, same unit; an empty cell counts as 0.
 * @param ionic_strength_sd Standard deviation of ionic_strength, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of ln gamma. A refused call shows the error with the reason. */
export function davies_ln_gamma_u(
  a: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
  a_sd: number,
  ionic_strength_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.daviesLnGamma({
        a: measured(a, a_sd),
        z_plus,
        z_minus,
        ionic_strength: measured(ionic_strength, ionic_strength_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Pitzer mean ionic ln gamma of one salt with a standard deviation.
 * @customfunction PITZER_LN_GAMMA_U
 * @param a_phi Finite positive osmotic slope, (kg/mol)^(1/2).
 * @param beta0 Finite salt parameter, kg/mol.
 * @param beta1 Finite salt parameter, kg/mol.
 * @param c_phi Finite salt parameter, (kg/mol)^2.
 * @param alpha Finite positive salt parameter, (kg/mol)^(1/2).
 * @param z_m Whole cation charge, 1 or more (exact).
 * @param z_x Whole size of the anion charge, 1 or more (exact).
 * @param nu_m Whole cation count, 1 or more (exact).
 * @param nu_x Whole anion count, 1 or more (exact); the salt is neutral.
 * @param molality Finite nonnegative molality, mol/kg.
 * @param a_phi_sd Standard deviation of a_phi, same unit; an empty cell counts as 0.
 * @param beta0_sd Standard deviation of beta0, same unit; an empty cell counts as 0.
 * @param beta1_sd Standard deviation of beta1, same unit; an empty cell counts as 0.
 * @param c_phi_sd Standard deviation of c_phi, same unit; an empty cell counts as 0.
 * @param alpha_sd Standard deviation of alpha, same unit; an empty cell counts as 0.
 * @param molality_sd Standard deviation of molality, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of ln gamma. A refused call shows the error with the reason. */
export function pitzer_ln_gamma_u(
  a_phi: number,
  beta0: number,
  beta1: number,
  c_phi: number,
  alpha: number,
  z_m: number,
  z_x: number,
  nu_m: number,
  nu_x: number,
  molality: number,
  a_phi_sd: number,
  beta0_sd: number,
  beta1_sd: number,
  c_phi_sd: number,
  alpha_sd: number,
  molality_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.pitzerLnGamma({
        a_phi: measured(a_phi, a_phi_sd),
        beta0: measured(beta0, beta0_sd),
        beta1: measured(beta1, beta1_sd),
        c_phi: measured(c_phi, c_phi_sd),
        alpha: measured(alpha, alpha_sd),
        z_m,
        z_x,
        nu_m,
        nu_x,
        molality: measured(molality, molality_sd),
      }),
      "ln_gamma",
    ),
  );
}
/** Pitzer osmotic coefficient of one salt with a standard deviation.
 * @customfunction PITZER_OSMOTIC_COEFFICIENT_U
 * @param a_phi Finite positive osmotic slope, (kg/mol)^(1/2).
 * @param beta0 Finite salt parameter, kg/mol.
 * @param beta1 Finite salt parameter, kg/mol.
 * @param c_phi Finite salt parameter, (kg/mol)^2.
 * @param alpha Finite positive salt parameter, (kg/mol)^(1/2).
 * @param z_m Whole cation charge, 1 or more (exact).
 * @param z_x Whole size of the anion charge, 1 or more (exact).
 * @param nu_m Whole cation count, 1 or more (exact).
 * @param nu_x Whole anion count, 1 or more (exact); the salt is neutral.
 * @param molality Finite nonnegative molality, mol/kg.
 * @param a_phi_sd Standard deviation of a_phi, same unit; an empty cell counts as 0.
 * @param beta0_sd Standard deviation of beta0, same unit; an empty cell counts as 0.
 * @param beta1_sd Standard deviation of beta1, same unit; an empty cell counts as 0.
 * @param c_phi_sd Standard deviation of c_phi, same unit; an empty cell counts as 0.
 * @param alpha_sd Standard deviation of alpha, same unit; an empty cell counts as 0.
 * @param molality_sd Standard deviation of molality, same unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note of the osmotic coefficient. A refused call shows the error with the reason. */
export function pitzer_osmotic_coefficient_u(
  a_phi: number,
  beta0: number,
  beta1: number,
  c_phi: number,
  alpha: number,
  z_m: number,
  z_x: number,
  nu_m: number,
  nu_x: number,
  molality: number,
  a_phi_sd: number,
  beta0_sd: number,
  beta1_sd: number,
  c_phi_sd: number,
  alpha_sd: number,
  molality_sd: number,
): Cells {
  return call(() =>
    table(
      engine().f64.pitzerOsmoticCoefficient({
        a_phi: measured(a_phi, a_phi_sd),
        beta0: measured(beta0, beta0_sd),
        beta1: measured(beta1, beta1_sd),
        c_phi: measured(c_phi, c_phi_sd),
        alpha: measured(alpha, alpha_sd),
        z_m,
        z_x,
        nu_m,
        nu_x,
        molality: measured(molality, molality_sd),
      }),
      "osmotic_coefficient",
    ),
  );
}
