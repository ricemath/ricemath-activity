import type * as Api from "../../wasm/js/activity.js";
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

type R = number[][];
type Parts<S extends string, L extends string> = Record<S, number> & Record<L, number[]>;
function integer(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 4294967295)
    throw new ActivityError(STATUS.INVALID_INPUT, "invalid_input", name, "needs a whole u32");
  return value;
}
function unpack<S extends string, L extends string>(
  range: R,
  scalars: S[],
  lists: L[],
): Parts<S, L> {
  const data = range.flat();
  const out: Record<string, number | number[]> = {};
  for (const name of scalars) out[name] = integer(data.shift() ?? NaN, name);
  for (const name of lists) {
    const length = integer(data.shift() ?? NaN, name);
    if (length > data.length) throw new ActivityError(1, "invalid_input", name, "truncated range");
    out[name] = data.splice(0, length);
  }
  if (data.length) throw new ActivityError(1, "invalid_input", "range", "trailing entries");
  return out as Parts<S, L>;
}
function interaction(range: R): Omit<Api.InteractionArgs, "t" | "x"> {
  return unpack(range, ["n"], ["a", "b", "e", "f"]);
}
function groupsArgs(groups: R, psi: R, t: number, x: R): Api.UnifacArgs {
  const g = unpack(groups, ["n", "m"], ["r", "q", "main", "nu"]);
  const p = interaction(psi);
  g.main.forEach((value) => integer(value, "main"));
  return { ...g, ...p, n: g.n, psiN: p.n, t, x: x.flat() };
}
function regular(v: R, delta: R, t: number, x: R): Api.RegularArgs {
  return { v: v.flat(), delta: delta.flat(), t, x: x.flat() };
}
function mixture(table: R, t: number, x: R): Api.InteractionArgs {
  return { ...interaction(table), t, x: x.flat() };
}
function nrtl(tau: R, alpha: R, t: number, x: R): Api.NrtlArgs {
  return { ...mixture(tau, t, x), alpha: alpha.flat() };
}
function nrtlDt(tau: R, alpha: R, alpha_dt: R, t: number, x: R): Api.NrtlDtArgs {
  return { ...nrtl(tau, alpha, t, x), alpha_dt: alpha_dt.flat() };
}
function uniquac(r: R, q: R, tau: R, t: number, x: R): Api.UniquacArgs {
  return { ...mixture(tau, t, x), r: r.flat(), q: q.flat() };
}
function column(result: { ln_gamma?: readonly number[]; derivatives?: readonly number[] }): R {
  return (result.ln_gamma ?? result.derivatives ?? []).map((value) => [value]);
}
/** Margules binary composition derivatives.
 * @customfunction MARGULES_LN_GAMMA_DX
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless infinite-dilution logarithm.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless d(ln gamma_i)/dx1 as a column. */
export function margules_ln_gamma_dx(a12: number, a21: number, x1: number): R {
  return call(() => column(engine().f64.margulesLnGammaDx({ a12, a21, x1 })));
}
/** Margules stability.
 * @customfunction MARGULES_STABILITY
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless infinite-dilution logarithm.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless stability; negative inside spinodal. */
export function margules_stability(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.margulesStability({ a12, a21, x1 }).stability);
}
/** Van Laar binary composition derivatives.
 * @customfunction VAN_LAAR_LN_GAMMA_DX
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless d(ln gamma_i)/dx1 as a column. */
export function van_laar_ln_gamma_dx(a12: number, a21: number, x1: number): R {
  return call(() => column(engine().f64.vanLaarLnGammaDx({ a12, a21, x1 })));
}
/** Van Laar stability.
 * @customfunction VAN_LAAR_STABILITY
 * @param a12 Finite dimensionless logarithm.
 * @param a21 Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.
 * @param x1 Finite dimensionless mole fraction in [0,1].
 * @returns Dimensionless stability; negative inside spinodal. */
export function van_laar_stability(a12: number, a21: number, x1: number): number {
  return call(() => engine().f64.vanLaarStability({ a12, a21, x1 }).stability);
}
/** NRTL scaled mole-amount derivatives.
 * @customfunction NRTL_LN_GAMMA_DN
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column. */
export function nrtl_ln_gamma_dn(tau: R, alpha: R, t: number, x: R): R {
  return call(() => column(engine().f64.nrtlLnGammaDn(nrtl(tau, alpha, t, x))));
}
/** NRTL activity logarithms.
 * @customfunction NRTL_LN_GAMMA
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function nrtl_ln_gamma(tau: R, alpha: R, t: number, x: R): R {
  return call(() => column(engine().f64.nrtlLnGamma(nrtl(tau, alpha, t, x))));
}
/** NRTL excess Gibbs energy.
 * @customfunction NRTL_GIBBS_EXCESS
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function nrtl_gibbs_excess(tau: R, alpha: R, t: number, x: R): number {
  return call(() => engine().f64.nrtlGibbsExcess(nrtl(tau, alpha, t, x)).gibbs_excess);
}
/** Regular solution activity logarithms.
 * @customfunction REGULAR_LN_GAMMA
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function regular_ln_gamma(v: R, delta: R, t: number, x: R): R {
  return call(() => column(engine().f64.regularLnGamma(regular(v, delta, t, x))));
}
/** Regular solution excess Gibbs energy.
 * @customfunction REGULAR_GIBBS_EXCESS
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function regular_gibbs_excess(v: R, delta: R, t: number, x: R): number {
  return call(() => engine().f64.regularGibbsExcess(regular(v, delta, t, x)).gibbs_excess);
}
/** Regular solution flory huggins activity logarithms.
 * @customfunction REGULAR_FLORY_HUGGINS_LN_GAMMA
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function regular_flory_huggins_ln_gamma(v: R, delta: R, t: number, x: R): R {
  return call(() => column(engine().f64.regularFloryHugginsLnGamma(regular(v, delta, t, x))));
}
/** Regular solution flory huggins excess Gibbs energy.
 * @customfunction REGULAR_FLORY_HUGGINS_GIBBS_EXCESS
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function regular_flory_huggins_gibbs_excess(v: R, delta: R, t: number, x: R): number {
  return call(
    () => engine().f64.regularFloryHugginsGibbsExcess(regular(v, delta, t, x)).gibbs_excess,
  );
}
/** Regular solution scaled mole-amount derivatives.
 * @customfunction REGULAR_LN_GAMMA_DN
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column. */
export function regular_ln_gamma_dn(v: R, delta: R, t: number, x: R): R {
  return call(() => column(engine().f64.regularLnGammaDn(regular(v, delta, t, x))));
}
/** Regular solution flory huggins scaled mole-amount derivatives.
 * @customfunction REGULAR_FLORY_HUGGINS_LN_GAMMA_DN
 * @param v Finite positive molar volumes, m^3/mol, n entries.
 * @param delta Finite nonnegative solubility parameters, Pa^(1/2), n entries.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column. */
export function regular_flory_huggins_ln_gamma_dn(v: R, delta: R, t: number, x: R): R {
  return call(() => column(engine().f64.regularFloryHugginsLnGammaDn(regular(v, delta, t, x))));
}
/** UNIFAC scratch length.
 * @customfunction UNIFAC_WORK_LEN
 * @param n Whole component count in [0,4294967295], dimensionless.
 * @param g Whole subgroup count in [0,4294967295], dimensionless.
 * @returns Scratch entry count; digit text above 2^53. */
export function unifac_work_len(n: number, g: number): number | string {
  return call(() => {
    const value = engine().f64.unifacWorkLen({ n: integer(n, "n"), g: integer(g, "g") }).work_len;
    return typeof value === "bigint" && value > 9007199254740992n
      ? value.toString()
      : Number(value);
  });
}
/** UNIFAC activity logarithms.
 * @customfunction UNIFAC_LN_GAMMA
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function unifac_ln_gamma(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacLnGamma(groupsArgs(groups, psi, t, x))));
}
/** UNIFAC excess Gibbs energy.
 * @customfunction UNIFAC_GIBBS_EXCESS
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function unifac_gibbs_excess(groups: R, psi: R, t: number, x: R): number {
  return call(() => engine().f64.unifacGibbsExcess(groupsArgs(groups, psi, t, x)).gibbs_excess);
}
/** UNIFAC dortmund activity logarithms.
 * @customfunction UNIFAC_DORTMUND_LN_GAMMA
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function unifac_dortmund_ln_gamma(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacDortmundLnGamma(groupsArgs(groups, psi, t, x))));
}
/** UNIFAC dortmund excess Gibbs energy.
 * @customfunction UNIFAC_DORTMUND_GIBBS_EXCESS
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function unifac_dortmund_gibbs_excess(groups: R, psi: R, t: number, x: R): number {
  return call(
    () => engine().f64.unifacDortmundGibbsExcess(groupsArgs(groups, psi, t, x)).gibbs_excess,
  );
}
/** UNIQUAC activity logarithms.
 * @customfunction UNIQUAC_LN_GAMMA
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function uniquac_ln_gamma(r: R, q: R, tau: R, t: number, x: R): R {
  return call(() => column(engine().f64.uniquacLnGamma(uniquac(r, q, tau, t, x))));
}
/** UNIQUAC scaled mole-amount derivatives.
 * @customfunction UNIQUAC_LN_GAMMA_DN
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column. */
export function uniquac_ln_gamma_dn(r: R, q: R, tau: R, t: number, x: R): R {
  return call(() => column(engine().f64.uniquacLnGammaDn(uniquac(r, q, tau, t, x))));
}
/** UNIQUAC excess Gibbs energy.
 * @customfunction UNIQUAC_GIBBS_EXCESS
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function uniquac_gibbs_excess(r: R, q: R, tau: R, t: number, x: R): number {
  return call(() => engine().f64.uniquacGibbsExcess(uniquac(r, q, tau, t, x)).gibbs_excess);
}
/** Debye-Hueckel limiting law.
 * @customfunction DHLL_LN_GAMMA
 * @param a Finite positive slope, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more.
 * @param z_minus Whole size of the anion charge, 1 or more.
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @returns Dimensionless natural logarithm of the mean ionic activity coefficient. */
export function dhll_ln_gamma(
  a: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
): number {
  return call(() => engine().f64.dhllLnGamma({ a, z_plus, z_minus, ionic_strength }).ln_gamma);
}
/** Extended Debye-Hueckel equation.
 * @customfunction EDH_LN_GAMMA
 * @param a Finite positive slope, (kg/mol)^(1/2).
 * @param ba Finite nonnegative ion size term, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more.
 * @param z_minus Whole size of the anion charge, 1 or more.
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @returns Dimensionless natural logarithm of the mean ionic activity coefficient. */
export function edh_ln_gamma(
  a: number,
  ba: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
): number {
  return call(() => engine().f64.edhLnGamma({ a, ba, z_plus, z_minus, ionic_strength }).ln_gamma);
}
/** Davies equation.
 * @customfunction DAVIES_LN_GAMMA
 * @param a Finite positive slope, (kg/mol)^(1/2).
 * @param z_plus Whole cation charge, 1 or more.
 * @param z_minus Whole size of the anion charge, 1 or more.
 * @param ionic_strength Finite nonnegative ionic strength, mol/kg.
 * @returns Dimensionless natural logarithm of the mean ionic activity coefficient. */
export function davies_ln_gamma(
  a: number,
  z_plus: number,
  z_minus: number,
  ionic_strength: number,
): number {
  return call(() => engine().f64.daviesLnGamma({ a, z_plus, z_minus, ionic_strength }).ln_gamma);
}
/** Pitzer mean ionic activity logarithm of one salt.
 * @customfunction PITZER_LN_GAMMA
 * @param a_phi Finite positive osmotic slope, (kg/mol)^(1/2).
 * @param beta0 Finite salt parameter, kg/mol.
 * @param beta1 Finite salt parameter, kg/mol.
 * @param c_phi Finite salt parameter, (kg/mol)^2.
 * @param alpha Finite positive salt parameter, (kg/mol)^(1/2).
 * @param z_m Whole cation charge, 1 or more.
 * @param z_x Whole size of the anion charge, 1 or more.
 * @param nu_m Whole cation count, 1 or more.
 * @param nu_x Whole anion count, 1 or more; the salt is neutral.
 * @param molality Finite nonnegative molality, mol/kg.
 * @returns Dimensionless natural logarithm of the mean ionic activity coefficient. */
export function pitzer_ln_gamma(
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
): number {
  const salt = { a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality };
  return call(() => engine().f64.pitzerLnGamma(salt).ln_gamma);
}
/** Pitzer osmotic coefficient of one salt.
 * @customfunction PITZER_OSMOTIC_COEFFICIENT
 * @param a_phi Finite positive osmotic slope, (kg/mol)^(1/2).
 * @param beta0 Finite salt parameter, kg/mol.
 * @param beta1 Finite salt parameter, kg/mol.
 * @param c_phi Finite salt parameter, (kg/mol)^2.
 * @param alpha Finite positive salt parameter, (kg/mol)^(1/2).
 * @param z_m Whole cation charge, 1 or more.
 * @param z_x Whole size of the anion charge, 1 or more.
 * @param nu_m Whole cation count, 1 or more.
 * @param nu_x Whole anion count, 1 or more; the salt is neutral.
 * @param molality Finite nonnegative molality, mol/kg.
 * @returns Dimensionless osmotic coefficient. */
export function pitzer_osmotic_coefficient(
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
): number {
  const salt = { a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality };
  return call(() => engine().f64.pitzerOsmoticCoefficient(salt).osmotic_coefficient);
}
/** Wilson activity logarithms.
 * @customfunction WILSON_LN_GAMMA
 * @param lambda Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless ln gamma_i as a column. */
export function wilson_ln_gamma(lambda: R, t: number, x: R): R {
  return call(() => column(engine().f64.wilsonLnGamma(mixture(lambda, t, x))));
}
/** Wilson excess Gibbs energy.
 * @customfunction WILSON_GIBBS_EXCESS
 * @param lambda Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless gE/(R t). */
export function wilson_gibbs_excess(lambda: R, t: number, x: R): number {
  return call(() => engine().f64.wilsonGibbsExcess(mixture(lambda, t, x)).gibbs_excess);
}
/** Wilson temperature derivatives of the activity logarithms.
 * @customfunction WILSON_LN_GAMMA_DT
 * @param lambda Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns d(ln gamma_i)/dT in 1/K as a column */
export function wilson_ln_gamma_dt(lambda: R, t: number, x: R): R {
  return call(() => column(engine().f64.wilsonLnGammaDt(mixture(lambda, t, x))));
}
/** Wilson excess enthalpy.
 * @customfunction WILSON_EXCESS_ENTHALPY
 * @param lambda Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Excess enthalpy hE/R in K */
export function wilson_excess_enthalpy(lambda: R, t: number, x: R): number {
  return call(() => engine().f64.wilsonExcessEnthalpy(mixture(lambda, t, x)).excess_enthalpy);
}
/** NRTL temperature derivatives of the activity logarithms.
 * @customfunction NRTL_LN_GAMMA_DT
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param alpha_dt Finite temperature derivative of alpha, n*n entries, row-major, 1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns d(ln gamma_i)/dT in 1/K as a column */
export function nrtl_ln_gamma_dt(tau: R, alpha: R, alpha_dt: R, t: number, x: R): R {
  return call(() => column(engine().f64.nrtlLnGammaDt(nrtlDt(tau, alpha, alpha_dt, t, x))));
}
/** NRTL excess enthalpy.
 * @customfunction NRTL_EXCESS_ENTHALPY
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param alpha Finite nonnegative dimensionless n*n entries, row-major.
 * @param alpha_dt Finite temperature derivative of alpha, n*n entries, row-major, 1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Excess enthalpy hE/R in K */
export function nrtl_excess_enthalpy(tau: R, alpha: R, alpha_dt: R, t: number, x: R): number {
  return call(
    () => engine().f64.nrtlExcessEnthalpy(nrtlDt(tau, alpha, alpha_dt, t, x)).excess_enthalpy,
  );
}
/** UNIQUAC temperature derivatives of the activity logarithms.
 * @customfunction UNIQUAC_LN_GAMMA_DT
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns d(ln gamma_i)/dT in 1/K as a column */
export function uniquac_ln_gamma_dt(r: R, q: R, tau: R, t: number, x: R): R {
  return call(() => column(engine().f64.uniquacLnGammaDt(uniquac(r, q, tau, t, x))));
}
/** UNIQUAC excess enthalpy.
 * @customfunction UNIQUAC_EXCESS_ENTHALPY
 * @param r Finite positive dimensionless volume parameters, n entries.
 * @param q Finite positive dimensionless area parameters, n entries.
 * @param tau Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Excess enthalpy hE/R in K */
export function uniquac_excess_enthalpy(r: R, q: R, tau: R, t: number, x: R): number {
  return call(() => engine().f64.uniquacExcessEnthalpy(uniquac(r, q, tau, t, x)).excess_enthalpy);
}
/** Wilson scaled mole-amount derivatives.
 * @customfunction WILSON_LN_GAMMA_DN
 * @param lambda Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column */
export function wilson_ln_gamma_dn(lambda: R, t: number, x: R): R {
  return call(() => column(engine().f64.wilsonLnGammaDn(mixture(lambda, t, x))));
}
/** UNIFAC temperature derivatives of the activity logarithms.
 * @customfunction UNIFAC_LN_GAMMA_DT
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Derivative of ln gamma_i with respect to T in 1/K as a column */
export function unifac_ln_gamma_dt(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacLnGammaDt(groupsArgs(groups, psi, t, x))));
}
/** UNIFAC excess enthalpy.
 * @customfunction UNIFAC_EXCESS_ENTHALPY
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Excess enthalpy in J/mol */
export function unifac_excess_enthalpy(groups: R, psi: R, t: number, x: R): number {
  return call(
    () => engine().f64.unifacExcessEnthalpy(groupsArgs(groups, psi, t, x)).excess_enthalpy,
  );
}
/** UNIFAC scaled mole-amount derivatives.
 * @customfunction UNIFAC_LN_GAMMA_DN
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column */
export function unifac_ln_gamma_dn(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacLnGammaDn(groupsArgs(groups, psi, t, x))));
}
/** UNIFAC Dortmund temperature derivatives of the activity logarithms.
 * @customfunction UNIFAC_DORTMUND_LN_GAMMA_DT
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Derivative of ln gamma_i with respect to T in 1/K as a column */
export function unifac_dortmund_ln_gamma_dt(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacDortmundLnGammaDt(groupsArgs(groups, psi, t, x))));
}
/** UNIFAC Dortmund excess enthalpy.
 * @customfunction UNIFAC_DORTMUND_EXCESS_ENTHALPY
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Excess enthalpy in J/mol */
export function unifac_dortmund_excess_enthalpy(groups: R, psi: R, t: number, x: R): number {
  return call(
    () => engine().f64.unifacDortmundExcessEnthalpy(groupsArgs(groups, psi, t, x)).excess_enthalpy,
  );
}
/** UNIFAC Dortmund scaled mole-amount derivatives.
 * @customfunction UNIFAC_DORTMUND_LN_GAMMA_DN
 * @param groups Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.
 * @param psi Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.
 * @param t Finite positive temperature in K.
 * @param x Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.
 * @returns Dimensionless row-major s*d(ln gamma_i)/dN_k as a column */
export function unifac_dortmund_ln_gamma_dn(groups: R, psi: R, t: number, x: R): R {
  return call(() => column(engine().f64.unifacDortmundLnGammaDn(groupsArgs(groups, psi, t, x))));
}
