import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';

// Declarations of wasm/js/activity.js (see docs/wasm.md).

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NOT_CONVERGED: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_CALL: 100;
}>;

export class ActivityError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export type List = readonly number[] | Float64Array;

export interface BinaryArgs { a12: number; a21: number; x1: number }
export interface InteractionArgs { n: number; a: List; b: List; e: List; f: List; t: number; x: List }
export interface NrtlArgs extends InteractionArgs { alpha: List }
export interface NrtlDtArgs extends NrtlArgs { alpha_dt: List }
export interface UniquacArgs extends InteractionArgs { r: List; q: List }
export interface RegularArgs { v: List; delta: List; t: number; x: List }
export interface UnifacArgs extends InteractionArgs {
  m: number; r: List; q: List; main: List; nu: List; psiN: number;
}
export interface WorkLenArgs { n: number; g: number }
export interface BubbleArgs { psat: List; x: List; slot: number }
export interface DewArgs { psat: List; y: List; slot: number }

export interface DhllArgs { a: number; z_plus: number; z_minus: number; ionic_strength: number }
export interface EdhArgs extends DhllArgs { ba: number }
export interface PitzerArgs {
  a_phi: number; beta0: number; beta1: number; c_phi: number; alpha: number;
  z_m: number; z_x: number; nu_m: number; nu_x: number; molality: number;
}

export interface IonLnGammaResult { readonly ln_gamma: number }
export interface OsmoticResult { readonly osmotic_coefficient: number }
export interface LnGammaResult { readonly ln_gamma: readonly number[] }
export interface GibbsExcessResult { readonly gibbs_excess: number }
export interface DerivativesResult { readonly derivatives: readonly number[] }
export interface ExcessEnthalpyResult { readonly excess_enthalpy: number }
export interface StabilityResult { readonly stability: number }
export interface WorkLenResult { readonly work_len: number | bigint }
export interface BubbleResult { readonly pressure: number; readonly y: readonly number[] }
export interface DewResult { readonly pressure: number; readonly x: readonly number[] }
export type AnyResult =
  | LnGammaResult | GibbsExcessResult | DerivativesResult | StabilityResult
  | WorkLenResult | BubbleResult | DewResult | IonLnGammaResult | OsmoticResult
  | ExcessEnthalpyResult;


/** A measured number: a value and its standard deviation (in the unit of the value). */
export interface Measured { value: number; stdDev: number }
/** An uncertain output: the value has the bits of the plain result. */
export interface MeasuredOut { readonly value: number; readonly stdDev: number; readonly gradient: readonly number[] }
/** Warnings (near_limit) and the outputs that are unavailable, with the reason. */
export interface UncertainExtras {
  readonly warnings: readonly string[];
  readonly unavailable: Readonly<Record<string, string>>;
}
type Real = number | Measured;
export interface UBinaryArgs { a12: Real; a21: Real; x1: Real }
export interface UDhllArgs { a: Real; z_plus: number; z_minus: number; ionic_strength: Real }
export interface UEdhArgs extends UDhllArgs { ba: Real }
export interface UPitzerArgs {
  a_phi: Real; beta0: Real; beta1: Real; c_phi: Real; alpha: Real;
  z_m: number; z_x: number; nu_m: number; nu_x: number; molality: Real;
}
export interface ULnGammaResult extends UncertainExtras { readonly ln_gamma: readonly (MeasuredOut | null)[] }
export interface UDerivativesResult extends UncertainExtras { readonly derivatives: readonly (MeasuredOut | null)[] }
export interface UGibbsExcessResult extends UncertainExtras { readonly gibbs_excess: MeasuredOut }
export interface UStabilityResult extends UncertainExtras { readonly stability: MeasuredOut }
export interface UIonLnGammaResult extends UncertainExtras { readonly ln_gamma: MeasuredOut }
export interface UOsmoticResult extends UncertainExtras { readonly osmotic_coefficient: MeasuredOut }

export interface Functions extends NumberForms {
  margulesLnGamma(args: BinaryArgs): LnGammaResult;
  margulesLnGamma(args: UBinaryArgs): ULnGammaResult;
  margulesGibbsExcess(args: BinaryArgs): GibbsExcessResult;
  margulesGibbsExcess(args: UBinaryArgs): UGibbsExcessResult;
  vanLaarLnGamma(args: BinaryArgs): LnGammaResult;
  vanLaarLnGamma(args: UBinaryArgs): ULnGammaResult;
  vanLaarGibbsExcess(args: BinaryArgs): GibbsExcessResult;
  vanLaarGibbsExcess(args: UBinaryArgs): UGibbsExcessResult;
  wilsonLnGamma(args: InteractionArgs): LnGammaResult;
  wilsonGibbsExcess(args: InteractionArgs): GibbsExcessResult;
  nrtlLnGamma(args: NrtlArgs): LnGammaResult;
  nrtlGibbsExcess(args: NrtlArgs): GibbsExcessResult;
  uniquacLnGamma(args: UniquacArgs): LnGammaResult;
  uniquacGibbsExcess(args: UniquacArgs): GibbsExcessResult;
  regularLnGamma(args: RegularArgs): LnGammaResult;
  regularGibbsExcess(args: RegularArgs): GibbsExcessResult;
  regularFloryHugginsLnGamma(args: RegularArgs): LnGammaResult;
  regularFloryHugginsGibbsExcess(args: RegularArgs): GibbsExcessResult;
  unifacLnGamma(args: UnifacArgs): LnGammaResult;
  unifacGibbsExcess(args: UnifacArgs): GibbsExcessResult;
  unifacDortmundLnGamma(args: UnifacArgs): LnGammaResult;
  unifacDortmundGibbsExcess(args: UnifacArgs): GibbsExcessResult;
  unifacWorkLen(args: WorkLenArgs): WorkLenResult;
  margulesLnGammaDx(args: BinaryArgs): DerivativesResult;
  margulesLnGammaDx(args: UBinaryArgs): UDerivativesResult;
  margulesStability(args: BinaryArgs): StabilityResult;
  margulesStability(args: UBinaryArgs): UStabilityResult;
  vanLaarLnGammaDx(args: BinaryArgs): DerivativesResult;
  vanLaarLnGammaDx(args: UBinaryArgs): UDerivativesResult;
  vanLaarStability(args: BinaryArgs): StabilityResult;
  vanLaarStability(args: UBinaryArgs): UStabilityResult;
  nrtlLnGammaDn(args: NrtlArgs): DerivativesResult;
  regularLnGammaDn(args: RegularArgs): DerivativesResult;
  regularFloryHugginsLnGammaDn(args: RegularArgs): DerivativesResult;
  uniquacLnGammaDn(args: UniquacArgs): DerivativesResult;
  bubblePressure(args: BubbleArgs): BubbleResult;
  dewPressure(args: DewArgs): DewResult;
  dhllLnGamma(args: DhllArgs): IonLnGammaResult;
  dhllLnGamma(args: UDhllArgs): UIonLnGammaResult;
  edhLnGamma(args: EdhArgs): IonLnGammaResult;
  edhLnGamma(args: UEdhArgs): UIonLnGammaResult;
  daviesLnGamma(args: DhllArgs): IonLnGammaResult;
  daviesLnGamma(args: UDhllArgs): UIonLnGammaResult;
  pitzerLnGamma(args: PitzerArgs): IonLnGammaResult;
  pitzerLnGamma(args: UPitzerArgs): UIonLnGammaResult;
  pitzerOsmoticCoefficient(args: PitzerArgs): OsmoticResult;
  pitzerOsmoticCoefficient(args: UPitzerArgs): UOsmoticResult;
  wilsonLnGammaDt(args: InteractionArgs): DerivativesResult;
  wilsonExcessEnthalpy(args: InteractionArgs): ExcessEnthalpyResult;
  nrtlLnGammaDt(args: NrtlDtArgs): DerivativesResult;
  nrtlExcessEnthalpy(args: NrtlDtArgs): ExcessEnthalpyResult;
  uniquacLnGammaDt(args: UniquacArgs): DerivativesResult;
  uniquacExcessEnthalpy(args: UniquacArgs): ExcessEnthalpyResult;
  wilsonLnGammaDn(args: InteractionArgs): DerivativesResult;
  unifacLnGammaDt(args: UnifacArgs): DerivativesResult;
  unifacExcessEnthalpy(args: UnifacArgs): ExcessEnthalpyResult;
  unifacLnGammaDn(args: UnifacArgs): DerivativesResult;
  unifacDortmundLnGammaDt(args: UnifacArgs): DerivativesResult;
  unifacDortmundExcessEnthalpy(args: UnifacArgs): ExcessEnthalpyResult;
  unifacDortmundLnGammaDn(args: UnifacArgs): DerivativesResult;
}

export interface Precision extends Functions {
  call(name: string, args: Record<string, number | List> | List): AnyResult;
}

export type HostCallback = (composition: number[]) => ArrayLike<number>;

export interface Activity {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** Without `source`, loads the activity.wasm file packaged next to activity.js. */
export function load(
  source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module,
  callbacks?: HostCallback[],
): Promise<Activity>;
