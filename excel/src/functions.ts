import { call, engine } from "./engine.ts";

/**
 * Margules activity logarithms for a binary mixture.
 * @customfunction MARGULES_LN_GAMMA
 * @param a12 Dimensionless finite infinite-dilution logarithm of component 1.
 * @param a21 Dimensionless finite infinite-dilution logarithm of component 2.
 * @param x1 Dimensionless finite mole fraction of component 1 in [0, 1].
 * @returns Dimensionless ln gamma_1, ln gamma_2 as a column.
 */
export function margules_ln_gamma(a12: number, a21: number, x1: number): number[][] {
  return call(() =>
    engine()
      .f64.margulesLnGamma({ a12, a21, x1 })
      .ln_gamma.map((v) => [v]),
  );
}

/**
 * Margules excess Gibbs energy for a binary mixture.
 * @customfunction MARGULES_GIBBS_EXCESS
 * @param a12 Dimensionless finite infinite-dilution logarithm of component 1.
 * @param a21 Dimensionless finite infinite-dilution logarithm of component 2.
 * @param x1 Dimensionless finite mole fraction of component 1 in [0, 1].
 * @returns Dimensionless gE / (R t).
 */
export function margules_gibbs_excess(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.margulesGibbsExcess({ a12, a21, x1 }).gibbs_excess);
}

/**
 * Van Laar activity logarithms for a binary mixture.
 * @customfunction VAN_LAAR_LN_GAMMA
 * @param a12 Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Dimensionless finite mole fraction of component 1 in [0, 1].
 * @returns Dimensionless ln gamma_1, ln gamma_2 as a column.
 */
export function van_laar_ln_gamma(a12: number, a21: number, x1: number): number[][] {
  return call(() =>
    engine()
      .f64.vanLaarLnGamma({ a12, a21, x1 })
      .ln_gamma.map((v) => [v]),
  );
}

/**
 * Van Laar excess Gibbs energy for a binary mixture.
 * @customfunction VAN_LAAR_GIBBS_EXCESS
 * @param a12 Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.
 * @param a21 Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.
 * @param x1 Dimensionless finite mole fraction of component 1 in [0, 1].
 * @returns Dimensionless gE / (R t).
 */
export function van_laar_gibbs_excess(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.vanLaarGibbsExcess({ a12, a21, x1 }).gibbs_excess);
}
