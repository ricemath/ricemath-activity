// The declarations preserve plain calls and distinguish exact and rounded forms.
import type { Activity, Ratio, RatioInput } from '../js/activity.js';
declare const activity: Activity;
const mixed: RatioInput = { num: 1n, den: 2n };
const exact: Ratio = activity.f64.margulesGibbsExcessRatio({ a12: 1n, a21: 1n, x1: mixed }).gibbs_excess;
const single: number = activity.f64.margulesGibbsExcessF32({ a12: 1, a21: 1, x1: 0.5 }).gibbs_excess;
const rounded: readonly number[] = activity.f32.margulesLnGammaRatio({ a12: 1n, a21: mixed, x1: 0n }).ln_gamma;
const integer: Ratio = activity.f64.margulesStabilityI64({ a12: 1n, a21: 1n, x1: 0n }).stability;
void [exact, single, rounded, integer];
// @ts-expect-error Ratio real inputs require bigint or bigint pairs.
activity.f64.margulesLnGammaRatio({ a12: 1, a21: 1n, x1: 0n });
// @ts-expect-error I64 inputs do not accept ratio pairs.
activity.f64.margulesLnGammaI64({ a12: mixed, a21: 1n, x1: 0n });
// @ts-expect-error Rounded logarithms do not return exact ratio pairs.
const invalid: Ratio = activity.f64.dhllLnGammaRatio({ a: 1n, z_plus: 1, z_minus: 1, ionic_strength: mixed }).ln_gamma;
void invalid;
