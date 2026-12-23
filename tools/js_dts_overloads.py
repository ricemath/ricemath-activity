"""One-time edit helper: add uncertain overloads to wasm/js/activity.d.ts (idempotent)."""
import re
import sys
from pathlib import Path

PATH = sys.argv[1]
s = Path(PATH).read_text(encoding="utf-8")
if "UBinaryArgs" in s:
    sys.exit(0)
types = """
/** A measured number: a value and its standard deviation (in the unit of the value). */
export interface Measured { value: number; stdDev: number }
/** An uncertain output: the value has the bits of the plain result. */
export interface MeasuredOut {
  readonly value: number;
  readonly stdDev: number;
  readonly gradient: readonly number[];
}
/** Warnings (near_limit) and the outputs that are unavailable, with the reason. */
export interface UncertainExtras {
  readonly warnings: readonly string[];
  readonly unavailable: Readonly<Record<string, string>>;
}
type Real = number | Measured;
export interface UBinaryArgs { a12: Real; a21: Real; x1: Real }
export interface UDhllArgs {
  a: Real; z_plus: number; z_minus: number; ionic_strength: Real;
}
export interface UEdhArgs extends UDhllArgs { ba: Real }
export interface UPitzerArgs {
  a_phi: Real; beta0: Real; beta1: Real; c_phi: Real; alpha: Real;
  z_m: number; z_x: number; nu_m: number; nu_x: number; molality: Real;
}
export interface ULnGammaResult extends UncertainExtras {
  readonly ln_gamma: readonly (MeasuredOut | null)[];
}
export interface UDerivativesResult extends UncertainExtras {
  readonly derivatives: readonly (MeasuredOut | null)[];
}
export interface UGibbsExcessResult extends UncertainExtras { readonly gibbs_excess: MeasuredOut }
export interface UStabilityResult extends UncertainExtras { readonly stability: MeasuredOut }
export interface UIonLnGammaResult extends UncertainExtras { readonly ln_gamma: MeasuredOut }
export interface UOsmoticResult extends UncertainExtras {
  readonly osmotic_coefficient: MeasuredOut;
}
"""
s = s.replace("export interface Functions {", types + "\nexport interface Functions {", 1)
ov = {
    "margulesLnGamma": ("UBinaryArgs", "ULnGammaResult"),
    "margulesGibbsExcess": ("UBinaryArgs", "UGibbsExcessResult"),
    "vanLaarLnGamma": ("UBinaryArgs", "ULnGammaResult"),
    "vanLaarGibbsExcess": ("UBinaryArgs", "UGibbsExcessResult"),
    "margulesLnGammaDx": ("UBinaryArgs", "UDerivativesResult"),
    "margulesStability": ("UBinaryArgs", "UStabilityResult"),
    "vanLaarLnGammaDx": ("UBinaryArgs", "UDerivativesResult"),
    "vanLaarStability": ("UBinaryArgs", "UStabilityResult"),
    "dhllLnGamma": ("UDhllArgs", "UIonLnGammaResult"),
    "edhLnGamma": ("UEdhArgs", "UIonLnGammaResult"),
    "daviesLnGamma": ("UDhllArgs", "UIonLnGammaResult"),
    "pitzerLnGamma": ("UPitzerArgs", "UIonLnGammaResult"),
    "pitzerOsmoticCoefficient": ("UPitzerArgs", "UOsmoticResult"),
}
for name, (a, r) in ov.items():
    pat = re.compile(r"^(  " + name + r"\(args: \w+\): \w+;)$", re.MULTILINE)
    if not pat.search(s):
        sys.exit("missing " + name)
    extra = "\n  " + name + "(args: " + a + "): " + r + ";"
    s = pat.sub(lambda m, extra=extra: m.group(1) + extra, s, count=1)
Path(PATH).write_text(s, encoding="utf-8")
