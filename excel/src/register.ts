import { load } from "../../wasm/js/activity.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  MARGULES_LN_GAMMA: functions.margules_ln_gamma,
  WILSON_LN_GAMMA_DT: functions.wilson_ln_gamma_dt,
  WILSON_EXCESS_ENTHALPY: functions.wilson_excess_enthalpy,
  NRTL_LN_GAMMA_DT: functions.nrtl_ln_gamma_dt,
  NRTL_EXCESS_ENTHALPY: functions.nrtl_excess_enthalpy,
  UNIQUAC_LN_GAMMA_DT: functions.uniquac_ln_gamma_dt,
  UNIQUAC_EXCESS_ENTHALPY: functions.uniquac_excess_enthalpy,
  WILSON_LN_GAMMA_DN: functions.wilson_ln_gamma_dn,
  UNIFAC_LN_GAMMA_DT: functions.unifac_ln_gamma_dt,
  UNIFAC_EXCESS_ENTHALPY: functions.unifac_excess_enthalpy,
  UNIFAC_LN_GAMMA_DN: functions.unifac_ln_gamma_dn,
  UNIFAC_DORTMUND_LN_GAMMA_DT: functions.unifac_dortmund_ln_gamma_dt,
  UNIFAC_DORTMUND_EXCESS_ENTHALPY: functions.unifac_dortmund_excess_enthalpy,
  UNIFAC_DORTMUND_LN_GAMMA_DN: functions.unifac_dortmund_ln_gamma_dn,
  MARGULES_GIBBS_EXCESS: functions.margules_gibbs_excess,
  VAN_LAAR_LN_GAMMA: functions.van_laar_ln_gamma,
  VAN_LAAR_GIBBS_EXCESS: functions.van_laar_gibbs_excess,
  MARGULES_LN_GAMMA_DX: functions.margules_ln_gamma_dx,
  MARGULES_STABILITY: functions.margules_stability,
  VAN_LAAR_LN_GAMMA_DX: functions.van_laar_ln_gamma_dx,
  VAN_LAAR_STABILITY: functions.van_laar_stability,
  NRTL_LN_GAMMA_DN: functions.nrtl_ln_gamma_dn,
  NRTL_LN_GAMMA: functions.nrtl_ln_gamma,
  NRTL_GIBBS_EXCESS: functions.nrtl_gibbs_excess,
  REGULAR_LN_GAMMA: functions.regular_ln_gamma,
  REGULAR_GIBBS_EXCESS: functions.regular_gibbs_excess,
  REGULAR_FLORY_HUGGINS_LN_GAMMA: functions.regular_flory_huggins_ln_gamma,
  REGULAR_FLORY_HUGGINS_GIBBS_EXCESS: functions.regular_flory_huggins_gibbs_excess,
  REGULAR_LN_GAMMA_DN: functions.regular_ln_gamma_dn,
  REGULAR_FLORY_HUGGINS_LN_GAMMA_DN: functions.regular_flory_huggins_ln_gamma_dn,
  UNIFAC_WORK_LEN: functions.unifac_work_len,
  UNIFAC_LN_GAMMA: functions.unifac_ln_gamma,
  UNIFAC_GIBBS_EXCESS: functions.unifac_gibbs_excess,
  UNIFAC_DORTMUND_LN_GAMMA: functions.unifac_dortmund_ln_gamma,
  UNIFAC_DORTMUND_GIBBS_EXCESS: functions.unifac_dortmund_gibbs_excess,
  UNIQUAC_LN_GAMMA: functions.uniquac_ln_gamma,
  UNIQUAC_LN_GAMMA_DN: functions.uniquac_ln_gamma_dn,
  UNIQUAC_GIBBS_EXCESS: functions.uniquac_gibbs_excess,
  WILSON_LN_GAMMA: functions.wilson_ln_gamma,
  WILSON_GIBBS_EXCESS: functions.wilson_gibbs_excess,
  DHLL_LN_GAMMA: functions.dhll_ln_gamma,
  EDH_LN_GAMMA: functions.edh_ln_gamma,
  DAVIES_LN_GAMMA: functions.davies_ln_gamma,
  PITZER_LN_GAMMA: functions.pitzer_ln_gamma,
  PITZER_OSMOTIC_COEFFICIENT: functions.pitzer_osmotic_coefficient,
  MARGULES_LN_GAMMA_U: uncertain.margules_ln_gamma_u,
  MARGULES_GIBBS_EXCESS_U: uncertain.margules_gibbs_excess_u,
  VAN_LAAR_LN_GAMMA_U: uncertain.van_laar_ln_gamma_u,
  VAN_LAAR_GIBBS_EXCESS_U: uncertain.van_laar_gibbs_excess_u,
  MARGULES_LN_GAMMA_DX_U: uncertain.margules_ln_gamma_dx_u,
  MARGULES_STABILITY_U: uncertain.margules_stability_u,
  VAN_LAAR_LN_GAMMA_DX_U: uncertain.van_laar_ln_gamma_dx_u,
  VAN_LAAR_STABILITY_U: uncertain.van_laar_stability_u,
  DHLL_LN_GAMMA_U: uncertain.dhll_ln_gamma_u,
  EDH_LN_GAMMA_U: uncertain.edh_ln_gamma_u,
  DAVIES_LN_GAMMA_U: uncertain.davies_ln_gamma_u,
  PITZER_LN_GAMMA_U: uncertain.pitzer_ln_gamma_u,
  PITZER_OSMOTIC_COEFFICIENT_U: uncertain.pitzer_osmotic_coefficient_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./activity.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Activity module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
