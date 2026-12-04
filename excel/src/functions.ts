import { ActivityError, STATUS } from "../../wasm/js/activity.js";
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

// Packed ranges flatten row by row. [v] means length followed by v's entries.
// Interactions: n,[a],[b],[e],[f]; a,e dimensionless, b K, f 1/K;
// each coefficient list is empty or n*n finite entries with zero diagonal.
// Groups: n,m,[R],[Q],[main],[nu]; R,Q positive dimensionless, main in [0,m),
// nu nonnegative whole counts, n*g entries with a positive sum per component.
function integer(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 4294967295)
    throw new ActivityError(STATUS.INVALID_INPUT, "invalid_input", name, "needs a whole u32");
  return value;
}
function unpack(
  range: number[][],
  scalars: string[],
  lists: string[],
): Record<string, number | number[]> {
  const data = range.flat();
  const out: Record<string, number | number[]> = {};
  for (const name of scalars) out[name] = integer(data.shift() ?? NaN, name);
  for (const name of lists) {
    const length = integer(data.shift() ?? NaN, name);
    if (length > data.length) throw new ActivityError(1, "invalid_input", name, "truncated range");
    out[name] = data.splice(0, length);
  }
  if (data.length) throw new ActivityError(1, "invalid_input", "range", "trailing entries");
  return out;
}
function interaction(range: number[][]): import("../../wasm/js/activity.js").InteractionArgs {
  return unpack(
    range,
    ["n"],
    ["a", "b", "e", "f"],
  ) as unknown as import("../../wasm/js/activity.js").InteractionArgs;
}
function groupsArgs(
  groups: number[][],
  psi: number[][],
  t: number,
  x: number[][],
): import("../../wasm/js/activity.js").UnifacArgs {
  const group = unpack(groups, ["n", "m"], ["r", "q", "main", "nu"]);
  const table = interaction(psi);
  return {
    ...group,
    ...table,
    n: group.n,
    psiN: table.n,
    t,
    x: x.flat(),
  } as import("../../wasm/js/activity.js").UnifacArgs;
}
function column(values: readonly number[]): number[][] {
  return values.map((value) => [value]);
}

/** margules ln gamma dx.
 * @customfunction MARGULES_LN_GAMMA_DX
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless d(ln gamma_i)/dx1 as a column.
 */
export function margules_ln_gamma_dx(a12: number, a21: number, x1: number): number[][] {
  return call(() => column(engine().f64.margulesLnGammaDx({ a12, a21, x1 }).derivatives));
}

/** margules stability.
 * @customfunction MARGULES_STABILITY
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless stability; negative inside spinodal.
 */
export function margules_stability(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.margulesStability({ a12, a21, x1 }).stability);
}

/** van laar ln gamma dx.
 * @customfunction VAN_LAAR_LN_GAMMA_DX
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless d(ln gamma_i)/dx1 as a column.
 */
export function van_laar_ln_gamma_dx(a12: number, a21: number, x1: number): number[][] {
  return call(() => column(engine().f64.vanLaarLnGammaDx({ a12, a21, x1 }).derivatives));
}

/** van laar stability.
 * @customfunction VAN_LAAR_STABILITY
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless stability; negative inside spinodal.
 */
export function van_laar_stability(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.vanLaarStability({ a12, a21, x1 }).stability);
}

/** nrtl ln gamma dn.
 * @customfunction NRTL_LN_GAMMA_DN
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column.
 */
export function nrtl_ln_gamma_dn(
  tau: number[][],
  alpha: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.nrtlLnGammaDn({ ...interaction(tau), alpha: alpha.flat(), t, x: x.flat() })
        .derivatives,
    ),
  );
}

/** nrtl ln gamma.
 * @customfunction NRTL_LN_GAMMA
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function nrtl_ln_gamma(
  tau: number[][],
  alpha: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.nrtlLnGamma({ ...interaction(tau), alpha: alpha.flat(), t, x: x.flat() })
        .ln_gamma,
    ),
  );
}

/** nrtl gibbs excess.
 * @customfunction NRTL_GIBBS_EXCESS
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function nrtl_gibbs_excess(
  tau: number[][],
  alpha: number[][],
  t: number,
  x: number[][],
): number {
  return call(
    () =>
      engine().f64.nrtlGibbsExcess({ ...interaction(tau), alpha: alpha.flat(), t, x: x.flat() })
        .gibbs_excess,
  );
}

/** regular ln gamma.
 * @customfunction REGULAR_LN_GAMMA
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function regular_ln_gamma(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.regularLnGamma({ v: v.flat(), delta: delta.flat(), t, x: x.flat() }).ln_gamma,
    ),
  );
}

/** regular gibbs excess.
 * @customfunction REGULAR_GIBBS_EXCESS
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function regular_gibbs_excess(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number {
  return call(
    () =>
      engine().f64.regularGibbsExcess({ v: v.flat(), delta: delta.flat(), t, x: x.flat() })
        .gibbs_excess,
  );
}

/** regular flory huggins ln gamma.
 * @customfunction REGULAR_FLORY_HUGGINS_LN_GAMMA
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function regular_flory_huggins_ln_gamma(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.regularFloryHugginsLnGamma({ v: v.flat(), delta: delta.flat(), t, x: x.flat() })
        .ln_gamma,
    ),
  );
}

/** regular flory huggins gibbs excess.
 * @customfunction REGULAR_FLORY_HUGGINS_GIBBS_EXCESS
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function regular_flory_huggins_gibbs_excess(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number {
  return call(
    () =>
      engine().f64.regularFloryHugginsGibbsExcess({
        v: v.flat(),
        delta: delta.flat(),
        t,
        x: x.flat(),
      }).gibbs_excess,
  );
}

/** regular ln gamma dn.
 * @customfunction REGULAR_LN_GAMMA_DN
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column.
 */
export function regular_ln_gamma_dn(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.regularLnGammaDn({ v: v.flat(), delta: delta.flat(), t, x: x.flat() })
        .derivatives,
    ),
  );
}

/** regular flory huggins ln gamma dn.
 * @customfunction REGULAR_FLORY_HUGGINS_LN_GAMMA_DN
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column.
 */
export function regular_flory_huggins_ln_gamma_dn(
  v: number[][],
  delta: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.regularFloryHugginsLnGammaDn({
        v: v.flat(),
        delta: delta.flat(),
        t,
        x: x.flat(),
      }).derivatives,
    ),
  );
}

/** unifac work len.
 * @customfunction UNIFAC_WORK_LEN
 * @param n Whole component count in [0,4294967295], dimensionless.
 * @param g Whole subgroup count in [0,4294967295], dimensionless.
 * @returns Scratch entry count; digit text above 2^53.
 */
export function unifac_work_len(n: number, g: number): number | string {
  return call(() => {
    const value = engine().f64.unifacWorkLen({ n: integer(n, "n"), g: integer(g, "g") }).work_len;
    return typeof value === "bigint" ? value.toString() : value;
  });
}

/** unifac ln gamma.
 * @customfunction UNIFAC_LN_GAMMA
 * @param groups Packed n,m,[R],[Q],[main],[nu]; dimensionless, positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function unifac_ln_gamma(
  groups: number[][],
  psi: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() => column(engine().f64.unifacLnGamma(groupsArgs(groups, psi, t, x)).ln_gamma));
}

/** unifac gibbs excess.
 * @customfunction UNIFAC_GIBBS_EXCESS
 * @param groups Packed n,m,[R],[Q],[main],[nu]; dimensionless, positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function unifac_gibbs_excess(
  groups: number[][],
  psi: number[][],
  t: number,
  x: number[][],
): number {
  return call(() => engine().f64.unifacGibbsExcess(groupsArgs(groups, psi, t, x)).gibbs_excess);
}

/** unifac dortmund ln gamma.
 * @customfunction UNIFAC_DORTMUND_LN_GAMMA
 * @param groups Packed n,m,[R],[Q],[main],[nu]; dimensionless, positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function unifac_dortmund_ln_gamma(
  groups: number[][],
  psi: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.unifacDortmundLnGamma(groupsArgs(groups, psi, t, x)).ln_gamma),
  );
}

/** unifac dortmund gibbs excess.
 * @customfunction UNIFAC_DORTMUND_GIBBS_EXCESS
 * @param groups Packed n,m,[R],[Q],[main],[nu]; dimensionless, positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function unifac_dortmund_gibbs_excess(
  groups: number[][],
  psi: number[][],
  t: number,
  x: number[][],
): number {
  return call(
    () => engine().f64.unifacDortmundGibbsExcess(groupsArgs(groups, psi, t, x)).gibbs_excess,
  );
}

/** uniquac ln gamma.
 * @customfunction UNIQUAC_LN_GAMMA
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function uniquac_ln_gamma(
  r: number[][],
  q: number[][],
  tau: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.uniquacLnGamma({ ...interaction(tau), r: r.flat(), q: q.flat(), t, x: x.flat() })
        .ln_gamma,
    ),
  );
}

/** uniquac ln gamma dn.
 * @customfunction UNIQUAC_LN_GAMMA_DN
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column.
 */
export function uniquac_ln_gamma_dn(
  r: number[][],
  q: number[][],
  tau: number[][],
  t: number,
  x: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.uniquacLnGammaDn({
        ...interaction(tau),
        r: r.flat(),
        q: q.flat(),
        t,
        x: x.flat(),
      }).derivatives,
    ),
  );
}

/** uniquac gibbs excess.
 * @customfunction UNIQUAC_GIBBS_EXCESS
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function uniquac_gibbs_excess(
  r: number[][],
  q: number[][],
  tau: number[][],
  t: number,
  x: number[][],
): number {
  return call(
    () =>
      engine().f64.uniquacGibbsExcess({
        ...interaction(tau),
        r: r.flat(),
        q: q.flat(),
        t,
        x: x.flat(),
      }).gibbs_excess,
  );
}

/** wilson ln gamma.
 * @customfunction WILSON_LN_GAMMA
 * @param lambda Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column.
 */
export function wilson_ln_gamma(lambda: number[][], t: number, x: number[][]): number[][] {
  return call(() =>
    column(engine().f64.wilsonLnGamma({ ...interaction(lambda), t, x: x.flat() }).ln_gamma),
  );
}

/** wilson gibbs excess.
 * @customfunction WILSON_GIBBS_EXCESS
 * @param lambda Packed n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t).
 */
export function wilson_gibbs_excess(lambda: number[][], t: number, x: number[][]): number {
  return call(
    () => engine().f64.wilsonGibbsExcess({ ...interaction(lambda), t, x: x.flat() }).gibbs_excess,
  );
}
