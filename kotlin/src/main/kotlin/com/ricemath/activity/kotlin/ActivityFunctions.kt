// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Copyright (c) 2026 Kevin J. Rice

package com.ricemath.activity.kotlin

import com.ricemath.activity.Activity
import com.ricemath.activity.Measured
import com.ricemath.activity.MeasuredResult

/** The error kinds of a rejected call. */
typealias ErrorKind = com.ricemath.activity.ActivityException.ErrorKind

/** The Java type `Activity.Pressure`. */
typealias Pressure = Activity.Pressure

/** The Java type `Activity.PressureF32`. */
typealias PressureF32 = Activity.PressureF32

/** The Java type `Activity.Interaction`. */
typealias Interaction = Activity.Interaction

/** The Java type `Activity.InteractionF32`. */
typealias InteractionF32 = Activity.InteractionF32

/** The Java type `Activity.Nrtl`. */
typealias Nrtl = Activity.Nrtl

/** The Java type `Activity.NrtlF32`. */
typealias NrtlF32 = Activity.NrtlF32

/** The Java type `Activity.Uniquac`. */
typealias Uniquac = Activity.Uniquac

/** The Java type `Activity.UniquacF32`. */
typealias UniquacF32 = Activity.UniquacF32

/** The Java type `Activity.Regular`. */
typealias Regular = Activity.Regular

/** The Java type `Activity.RegularF32`. */
typealias RegularF32 = Activity.RegularF32

/** The Java type `Activity.Groups`. */
typealias Groups = Activity.Groups

/** The Java type `Activity.GroupsF32`. */
typealias GroupsF32 = Activity.GroupsF32

/** The Java type `Activity.Unifac`. */
typealias Unifac = Activity.Unifac

/** The Java type `Activity.UnifacF32`. */
typealias UnifacF32 = Activity.UnifacF32

/** The Java type `Activity.ActivityCallback`. */
typealias ActivityCallback = Activity.ActivityCallback

/** The Java type `Activity.ActivityCallbackF32`. */
typealias ActivityCallbackF32 = Activity.ActivityCallbackF32

/** The molar gas constant in J/(mol K). */
const val GAS_CONSTANT: Double = Activity.GAS_CONSTANT

/**
 * Make a measured input: a value and its standard deviation.
 * @param value the nominal value
 * @param stdDev the standard deviation; 0 means an exact value
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured =
    Measured(value, stdDev)

/**
 * Return the native library version.
 * @return version text
 */
fun version(): String =
    Activity.version()

/**
 * Decode a C error code.
 * @param code C status code
 * @return the error kind
 */
fun errorKind(code: Int): ErrorKind =
    Activity.errorKind(code)

/**
 * Return the C spelling of an error kind.
 * @param kind error kind
 * @return the native name
 */
fun errorKindName(kind: ErrorKind): String =
    Activity.errorKindName(kind)

/**
 * Call margules_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesLnGamma(a12: Double, a21: Double, x1: Double): DoubleArray =
    Activity.margulesLnGamma(a12, a21, x1)

/**
 * Call margules_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesLnGamma(a12: Float, a21: Float, x1: Float): FloatArray =
    Activity.margulesLnGamma(a12, a21, x1)

/**
 * Call margules_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesGibbsExcess(a12: Double, a21: Double, x1: Double): Double =
    Activity.margulesGibbsExcess(a12, a21, x1)

/**
 * Call margules_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesGibbsExcess(a12: Float, a21: Float, x1: Float): Float =
    Activity.margulesGibbsExcess(a12, a21, x1)

/**
 * Call van_laar_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarLnGamma(a12: Double, a21: Double, x1: Double): DoubleArray =
    Activity.vanLaarLnGamma(a12, a21, x1)

/**
 * Call van_laar_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarLnGamma(a12: Float, a21: Float, x1: Float): FloatArray =
    Activity.vanLaarLnGamma(a12, a21, x1)

/**
 * Call van_laar_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarGibbsExcess(a12: Double, a21: Double, x1: Double): Double =
    Activity.vanLaarGibbsExcess(a12, a21, x1)

/**
 * Call van_laar_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarGibbsExcess(a12: Float, a21: Float, x1: Float): Float =
    Activity.vanLaarGibbsExcess(a12, a21, x1)

/**
 * Call wilson_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param lambda the lambda input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun wilsonLnGamma(lambda: Interaction, t: Double, x: DoubleArray): DoubleArray =
    Activity.wilsonLnGamma(lambda, t, x)

/**
 * Call wilson_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param lambda the lambda input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun wilsonLnGamma(lambda: InteractionF32, t: Float, x: FloatArray): FloatArray =
    Activity.wilsonLnGamma(lambda, t, x)

/**
 * Call wilson_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param lambda the lambda input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun wilsonGibbsExcess(lambda: Interaction, t: Double, x: DoubleArray): Double =
    Activity.wilsonGibbsExcess(lambda, t, x)

/**
 * Call wilson_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param lambda the lambda input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun wilsonGibbsExcess(lambda: InteractionF32, t: Float, x: FloatArray): Float =
    Activity.wilsonGibbsExcess(lambda, t, x)

/**
 * Call nrtl_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlLnGamma(model: Nrtl, t: Double, x: DoubleArray): DoubleArray =
    Activity.nrtlLnGamma(model, t, x)

/**
 * Call nrtl_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlLnGamma(model: NrtlF32, t: Float, x: FloatArray): FloatArray =
    Activity.nrtlLnGamma(model, t, x)

/**
 * Call nrtl_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlGibbsExcess(model: Nrtl, t: Double, x: DoubleArray): Double =
    Activity.nrtlGibbsExcess(model, t, x)

/**
 * Call nrtl_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlGibbsExcess(model: NrtlF32, t: Float, x: FloatArray): Float =
    Activity.nrtlGibbsExcess(model, t, x)

/**
 * Call uniquac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacLnGamma(model: Uniquac, t: Double, x: DoubleArray): DoubleArray =
    Activity.uniquacLnGamma(model, t, x)

/**
 * Call uniquac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacLnGamma(model: UniquacF32, t: Float, x: FloatArray): FloatArray =
    Activity.uniquacLnGamma(model, t, x)

/**
 * Call uniquac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacGibbsExcess(model: Uniquac, t: Double, x: DoubleArray): Double =
    Activity.uniquacGibbsExcess(model, t, x)

/**
 * Call uniquac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacGibbsExcess(model: UniquacF32, t: Float, x: FloatArray): Float =
    Activity.uniquacGibbsExcess(model, t, x)

/**
 * Call regular_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularLnGamma(model: Regular, t: Double, x: DoubleArray): DoubleArray =
    Activity.regularLnGamma(model, t, x)

/**
 * Call regular_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularLnGamma(model: RegularF32, t: Float, x: FloatArray): FloatArray =
    Activity.regularLnGamma(model, t, x)

/**
 * Call regular_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularGibbsExcess(model: Regular, t: Double, x: DoubleArray): Double =
    Activity.regularGibbsExcess(model, t, x)

/**
 * Call regular_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularGibbsExcess(model: RegularF32, t: Float, x: FloatArray): Float =
    Activity.regularGibbsExcess(model, t, x)

/**
 * Call regular_flory_huggins_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsLnGamma(model: Regular, t: Double, x: DoubleArray): DoubleArray =
    Activity.regularFloryHugginsLnGamma(model, t, x)

/**
 * Call regular_flory_huggins_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsLnGamma(model: RegularF32, t: Float, x: FloatArray): FloatArray =
    Activity.regularFloryHugginsLnGamma(model, t, x)

/**
 * Call regular_flory_huggins_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsGibbsExcess(model: Regular, t: Double, x: DoubleArray): Double =
    Activity.regularFloryHugginsGibbsExcess(model, t, x)

/**
 * Call regular_flory_huggins_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsGibbsExcess(model: RegularF32, t: Float, x: FloatArray): Float =
    Activity.regularFloryHugginsGibbsExcess(model, t, x)

/**
 * Call unifac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacLnGamma(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacLnGamma(model, t, x)

/**
 * Call unifac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacLnGamma(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacLnGamma(model, t, x)

/**
 * Call unifac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacGibbsExcess(model: Unifac, t: Double, x: DoubleArray): Double =
    Activity.unifacGibbsExcess(model, t, x)

/**
 * Call unifac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacGibbsExcess(model: UnifacF32, t: Float, x: FloatArray): Float =
    Activity.unifacGibbsExcess(model, t, x)

/**
 * Call unifac_dortmund_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacDortmundLnGamma(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacDortmundLnGamma(model, t, x)

/**
 * Call unifac_dortmund_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacDortmundLnGamma(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacDortmundLnGamma(model, t, x)

/**
 * Call unifac_dortmund_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacDortmundGibbsExcess(model: Unifac, t: Double, x: DoubleArray): Double =
    Activity.unifacDortmundGibbsExcess(model, t, x)

/**
 * Call unifac_dortmund_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun unifacDortmundGibbsExcess(model: UnifacF32, t: Float, x: FloatArray): Float =
    Activity.unifacDortmundGibbsExcess(model, t, x)

/**
 * Call unifac_work_len; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param n the n input; see the user page for units
 * @param g the g input; see the user page for units
 * @return the computed value(s)
 */
fun unifacWorkLen(n: Long, g: Long): Long =
    Activity.unifacWorkLen(n, g)

/**
 * Call unifac_dt_work_len; the scratch length is 7 * g.
 * @param g the number of subgroups
 * @return the required scratch length
 */
fun unifacDtWorkLen(g: Long): Long =
    Activity.unifacDtWorkLen(g)

/**
 * Call unifac_dn_work_len; the scratch length is 6 * g.
 * @param g the number of subgroups
 * @return the required scratch length
 */
fun unifacDnWorkLen(g: Long): Long =
    Activity.unifacDnWorkLen(g)

/**
 * Call margules_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesLnGammaDx(a12: Double, a21: Double, x1: Double): DoubleArray =
    Activity.margulesLnGammaDx(a12, a21, x1)

/**
 * Call margules_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesLnGammaDx(a12: Float, a21: Float, x1: Float): FloatArray =
    Activity.margulesLnGammaDx(a12, a21, x1)

/**
 * Call margules_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesStability(a12: Double, a21: Double, x1: Double): Double =
    Activity.margulesStability(a12, a21, x1)

/**
 * Call margules_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun margulesStability(a12: Float, a21: Float, x1: Float): Float =
    Activity.margulesStability(a12, a21, x1)

/**
 * Call van_laar_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarLnGammaDx(a12: Double, a21: Double, x1: Double): DoubleArray =
    Activity.vanLaarLnGammaDx(a12, a21, x1)

/**
 * Call van_laar_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarLnGammaDx(a12: Float, a21: Float, x1: Float): FloatArray =
    Activity.vanLaarLnGammaDx(a12, a21, x1)

/**
 * Call van_laar_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarStability(a12: Double, a21: Double, x1: Double): Double =
    Activity.vanLaarStability(a12, a21, x1)

/**
 * Call van_laar_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a12 the a12 input; see the user page for units
 * @param a21 the a21 input; see the user page for units
 * @param x1 the x1 input; see the user page for units
 * @return the computed value(s)
 */
fun vanLaarStability(a12: Float, a21: Float, x1: Float): Float =
    Activity.vanLaarStability(a12, a21, x1)

/**
 * Call nrtl_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlLnGammaDn(model: Nrtl, t: Double, x: DoubleArray): DoubleArray =
    Activity.nrtlLnGammaDn(model, t, x)

/**
 * Call nrtl_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun nrtlLnGammaDn(model: NrtlF32, t: Float, x: FloatArray): FloatArray =
    Activity.nrtlLnGammaDn(model, t, x)

/**
 * Call regular_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularLnGammaDn(model: Regular, t: Double, x: DoubleArray): DoubleArray =
    Activity.regularLnGammaDn(model, t, x)

/**
 * Call regular_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularLnGammaDn(model: RegularF32, t: Float, x: FloatArray): FloatArray =
    Activity.regularLnGammaDn(model, t, x)

/**
 * Call regular_flory_huggins_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsLnGammaDn(model: Regular, t: Double, x: DoubleArray): DoubleArray =
    Activity.regularFloryHugginsLnGammaDn(model, t, x)

/**
 * Call regular_flory_huggins_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun regularFloryHugginsLnGammaDn(model: RegularF32, t: Float, x: FloatArray): FloatArray =
    Activity.regularFloryHugginsLnGammaDn(model, t, x)

/**
 * Call uniquac_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacLnGammaDn(model: Uniquac, t: Double, x: DoubleArray): DoubleArray =
    Activity.uniquacLnGammaDn(model, t, x)

/**
 * Call uniquac_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param model the model input; see the user page for units
 * @param t the t input; see the user page for units
 * @param x the x input; see the user page for units
 * @return the computed value(s)
 */
fun uniquacLnGammaDn(model: UniquacF32, t: Float, x: FloatArray): FloatArray =
    Activity.uniquacLnGammaDn(model, t, x)

/**
 * Call bubble_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param psat the psat input; see the user page for units
 * @param x the x input; see the user page for units
 * @param lnGamma the lnGamma input; see the user page for units
 * @return the pressure and phase fractions
 */
fun bubblePressure(psat: DoubleArray, x: DoubleArray, lnGamma: ActivityCallback): Pressure =
    Activity.bubblePressure(psat, x, lnGamma)

/**
 * Call bubble_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param psat the psat input; see the user page for units
 * @param x the x input; see the user page for units
 * @param lnGamma the lnGamma input; see the user page for units
 * @return the pressure and phase fractions
 */
fun bubblePressure(psat: FloatArray, x: FloatArray, lnGamma: ActivityCallbackF32): PressureF32 =
    Activity.bubblePressure(psat, x, lnGamma)

/**
 * Call dew_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param psat the psat input; see the user page for units
 * @param y the y input; see the user page for units
 * @param lnGamma the lnGamma input; see the user page for units
 * @return the pressure and phase fractions
 */
fun dewPressure(psat: DoubleArray, y: DoubleArray, lnGamma: ActivityCallback): Pressure =
    Activity.dewPressure(psat, y, lnGamma)

/**
 * Call dew_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param psat the psat input; see the user page for units
 * @param y the y input; see the user page for units
 * @param lnGamma the lnGamma input; see the user page for units
 * @return the pressure and phase fractions
 */
fun dewPressure(psat: FloatArray, y: FloatArray, lnGamma: ActivityCallbackF32): PressureF32 =
    Activity.dewPressure(psat, y, lnGamma)

/**
 * Call dhll_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun dhllLnGamma(a: Double, zPlus: Double, zMinus: Double, ionicStrength: Double): Double =
    Activity.dhllLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Call dhll_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun dhllLnGamma(a: Float, zPlus: Float, zMinus: Float, ionicStrength: Float): Float =
    Activity.dhllLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Call edh_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param ba the ba input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun edhLnGamma(a: Double, ba: Double, zPlus: Double, zMinus: Double, ionicStrength: Double): Double =
    Activity.edhLnGamma(a, ba, zPlus, zMinus, ionicStrength)

/**
 * Call edh_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param ba the ba input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun edhLnGamma(a: Float, ba: Float, zPlus: Float, zMinus: Float, ionicStrength: Float): Float =
    Activity.edhLnGamma(a, ba, zPlus, zMinus, ionicStrength)

/**
 * Call davies_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun daviesLnGamma(a: Double, zPlus: Double, zMinus: Double, ionicStrength: Double): Double =
    Activity.daviesLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Call davies_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param a the a input; see the user page for units
 * @param zPlus the zPlus input; see the user page for units
 * @param zMinus the zMinus input; see the user page for units
 * @param ionicStrength the ionicStrength input; see the user page for units
 * @return the computed value(s)
 */
fun daviesLnGamma(a: Float, zPlus: Float, zMinus: Float, ionicStrength: Float): Float =
    Activity.daviesLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Call pitzer_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param aPhi the aPhi input; see the user page for units
 * @param beta0 the beta0 input; see the user page for units
 * @param beta1 the beta1 input; see the user page for units
 * @param cPhi the cPhi input; see the user page for units
 * @param alpha the alpha input; see the user page for units
 * @param zM the zM input; see the user page for units
 * @param zX the zX input; see the user page for units
 * @param nuM the nuM input; see the user page for units
 * @param nuX the nuX input; see the user page for units
 * @param molality the molality input; see the user page for units
 * @return the computed value(s)
 */
fun pitzerLnGamma(aPhi: Double, beta0: Double, beta1: Double, cPhi: Double, alpha: Double, zM: Double, zX: Double, nuM: Double, nuX: Double, molality: Double): Double =
    Activity.pitzerLnGamma(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Call pitzer_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param aPhi the aPhi input; see the user page for units
 * @param beta0 the beta0 input; see the user page for units
 * @param beta1 the beta1 input; see the user page for units
 * @param cPhi the cPhi input; see the user page for units
 * @param alpha the alpha input; see the user page for units
 * @param zM the zM input; see the user page for units
 * @param zX the zX input; see the user page for units
 * @param nuM the nuM input; see the user page for units
 * @param nuX the nuX input; see the user page for units
 * @param molality the molality input; see the user page for units
 * @return the computed value(s)
 */
fun pitzerLnGamma(aPhi: Float, beta0: Float, beta1: Float, cPhi: Float, alpha: Float, zM: Float, zX: Float, nuM: Float, nuX: Float, molality: Float): Float =
    Activity.pitzerLnGamma(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Call pitzer_osmotic_coefficient; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param aPhi the aPhi input; see the user page for units
 * @param beta0 the beta0 input; see the user page for units
 * @param beta1 the beta1 input; see the user page for units
 * @param cPhi the cPhi input; see the user page for units
 * @param alpha the alpha input; see the user page for units
 * @param zM the zM input; see the user page for units
 * @param zX the zX input; see the user page for units
 * @param nuM the nuM input; see the user page for units
 * @param nuX the nuX input; see the user page for units
 * @param molality the molality input; see the user page for units
 * @return the computed value(s)
 */
fun pitzerOsmoticCoefficient(aPhi: Double, beta0: Double, beta1: Double, cPhi: Double, alpha: Double, zM: Double, zX: Double, nuM: Double, nuX: Double, molality: Double): Double =
    Activity.pitzerOsmoticCoefficient(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Call pitzer_osmotic_coefficient; temperatures are K, compositions are mole amounts, energies are gE/(R T).
 * @param aPhi the aPhi input; see the user page for units
 * @param beta0 the beta0 input; see the user page for units
 * @param beta1 the beta1 input; see the user page for units
 * @param cPhi the cPhi input; see the user page for units
 * @param alpha the alpha input; see the user page for units
 * @param zM the zM input; see the user page for units
 * @param zX the zX input; see the user page for units
 * @param nuM the nuM input; see the user page for units
 * @param nuX the nuX input; see the user page for units
 * @param molality the molality input; see the user page for units
 * @return the computed value(s)
 */
fun pitzerOsmoticCoefficient(aPhi: Float, beta0: Float, beta1: Float, cPhi: Float, alpha: Float, zM: Float, zX: Float, nuM: Float, nuX: Float, molality: Float): Float =
    Activity.pitzerOsmoticCoefficient(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun wilsonLnGammaDt(model: Interaction, t: Double, x: DoubleArray): DoubleArray =
    Activity.wilsonLnGammaDt(model, t, x)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun wilsonLnGammaDt(model: InteractionF32, t: Float, x: FloatArray): FloatArray =
    Activity.wilsonLnGammaDt(model, t, x)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return molar excess enthalpy
 */
fun wilsonExcessEnthalpy(model: Interaction, t: Double, x: DoubleArray): Double =
    Activity.wilsonExcessEnthalpy(model, t, x)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return molar excess enthalpy
 */
fun wilsonExcessEnthalpy(model: InteractionF32, t: Float, x: FloatArray): Float =
    Activity.wilsonExcessEnthalpy(model, t, x)

/**
 * Amount derivative matrix, dimensionless and row-major.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun wilsonLnGammaDn(model: Interaction, t: Double, x: DoubleArray): DoubleArray =
    Activity.wilsonLnGammaDn(model, t, x)

/**
 * Amount derivative matrix, dimensionless and row-major.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun wilsonLnGammaDn(model: InteractionF32, t: Float, x: FloatArray): FloatArray =
    Activity.wilsonLnGammaDn(model, t, x)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
 * @return the derivative values
 */
fun nrtlLnGammaDt(model: Nrtl, t: Double, x: DoubleArray, alphaDt: DoubleArray): DoubleArray =
    Activity.nrtlLnGammaDt(model, t, x, alphaDt)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
 * @return the derivative values
 */
fun nrtlLnGammaDt(model: NrtlF32, t: Float, x: FloatArray, alphaDt: FloatArray): FloatArray =
    Activity.nrtlLnGammaDt(model, t, x, alphaDt)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
 * @return molar excess enthalpy
 */
fun nrtlExcessEnthalpy(model: Nrtl, t: Double, x: DoubleArray, alphaDt: DoubleArray): Double =
    Activity.nrtlExcessEnthalpy(model, t, x, alphaDt)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
 * @return molar excess enthalpy
 */
fun nrtlExcessEnthalpy(model: NrtlF32, t: Float, x: FloatArray, alphaDt: FloatArray): Float =
    Activity.nrtlExcessEnthalpy(model, t, x, alphaDt)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun uniquacLnGammaDt(model: Uniquac, t: Double, x: DoubleArray): DoubleArray =
    Activity.uniquacLnGammaDt(model, t, x)

/**
 * Temperature derivatives in 1/K.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the derivative values
 */
fun uniquacLnGammaDt(model: UniquacF32, t: Float, x: FloatArray): FloatArray =
    Activity.uniquacLnGammaDt(model, t, x)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return molar excess enthalpy
 */
fun uniquacExcessEnthalpy(model: Uniquac, t: Double, x: DoubleArray): Double =
    Activity.uniquacExcessEnthalpy(model, t, x)

/**
 * Molar excess enthalpy in J/mol.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return molar excess enthalpy
 */
fun uniquacExcessEnthalpy(model: UniquacF32, t: Float, x: FloatArray): Float =
    Activity.uniquacExcessEnthalpy(model, t, x)

/**
 * UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacLnGammaDt(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacLnGammaDt(model, t, x)

/**
 * UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacLnGammaDt(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacLnGammaDt(model, t, x)

/**
 * UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacLnGammaDn(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacLnGammaDn(model, t, x)

/**
 * UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacLnGammaDn(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacLnGammaDn(model, t, x)

/**
 * UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacExcessEnthalpy(model: Unifac, t: Double, x: DoubleArray): Double =
    Activity.unifacExcessEnthalpy(model, t, x)

/**
 * UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacExcessEnthalpy(model: UnifacF32, t: Float, x: FloatArray): Float =
    Activity.unifacExcessEnthalpy(model, t, x)

/**
 * Dortmund UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundLnGammaDt(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacDortmundLnGammaDt(model, t, x)

/**
 * Dortmund UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundLnGammaDt(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacDortmundLnGammaDt(model, t, x)

/**
 * Dortmund UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundLnGammaDn(model: Unifac, t: Double, x: DoubleArray): DoubleArray =
    Activity.unifacDortmundLnGammaDn(model, t, x)

/**
 * Dortmund UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundLnGammaDn(model: UnifacF32, t: Float, x: FloatArray): FloatArray =
    Activity.unifacDortmundLnGammaDn(model, t, x)

/**
 * Dortmund UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundExcessEnthalpy(model: Unifac, t: Double, x: DoubleArray): Double =
    Activity.unifacDortmundExcessEnthalpy(model, t, x)

/**
 * Dortmund UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
 * @param model caller supplied model parameters
 * @param t temperature in K
 * @param x mole amounts
 * @return the computed value(s)
 */
fun unifacDortmundExcessEnthalpy(model: UnifacF32, t: Float, x: FloatArray): Float =
    Activity.unifacDortmundExcessEnthalpy(model, t, x)

/**
 * Call margules_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesLnGamma(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult> =
    Activity.margulesLnGamma(a12, a21, x1)

/**
 * Lower-level form of margulesLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.margulesLnGammaPropagate(value, stdDev, correlation)

/**
 * Call margules_gibbs_excess with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesGibbsExcess(a12: Measured, a21: Measured, x1: Measured): MeasuredResult =
    Activity.margulesGibbsExcess(a12, a21, x1)

/**
 * Lower-level form of margulesGibbsExcess with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesGibbsExcessPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.margulesGibbsExcessPropagate(value, stdDev, correlation)

/**
 * Call margules_ln_gamma_dx with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesLnGammaDx(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult> =
    Activity.margulesLnGammaDx(a12, a21, x1)

/**
 * Lower-level form of margulesLnGammaDx with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesLnGammaDxPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.margulesLnGammaDxPropagate(value, stdDev, correlation)

/**
 * Call margules_stability with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesStability(a12: Measured, a21: Measured, x1: Measured): MeasuredResult =
    Activity.margulesStability(a12, a21, x1)

/**
 * Lower-level form of margulesStability with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun margulesStabilityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.margulesStabilityPropagate(value, stdDev, correlation)

/**
 * Call van_laar_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarLnGamma(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult> =
    Activity.vanLaarLnGamma(a12, a21, x1)

/**
 * Lower-level form of vanLaarLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.vanLaarLnGammaPropagate(value, stdDev, correlation)

/**
 * Call van_laar_gibbs_excess with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarGibbsExcess(a12: Measured, a21: Measured, x1: Measured): MeasuredResult =
    Activity.vanLaarGibbsExcess(a12, a21, x1)

/**
 * Lower-level form of vanLaarGibbsExcess with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarGibbsExcessPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.vanLaarGibbsExcessPropagate(value, stdDev, correlation)

/**
 * Call van_laar_ln_gamma_dx with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarLnGammaDx(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult> =
    Activity.vanLaarLnGammaDx(a12, a21, x1)

/**
 * Lower-level form of vanLaarLnGammaDx with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarLnGammaDxPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.vanLaarLnGammaDxPropagate(value, stdDev, correlation)

/**
 * Call van_laar_stability with measured inputs; the value has the bits of the plain call.
 * @param a12 the measured input; a count takes Measured.exact
 * @param a21 the measured input; a count takes Measured.exact
 * @param x1 the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarStability(a12: Measured, a21: Measured, x1: Measured): MeasuredResult =
    Activity.vanLaarStability(a12, a21, x1)

/**
 * Lower-level form of vanLaarStability with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun vanLaarStabilityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.vanLaarStabilityPropagate(value, stdDev, correlation)

/**
 * Call dhll_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param a the measured input; a count takes Measured.exact
 * @param zPlus the measured input; a count takes Measured.exact
 * @param zMinus the measured input; a count takes Measured.exact
 * @param ionicStrength the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun dhllLnGamma(a: Measured, zPlus: Measured, zMinus: Measured, ionicStrength: Measured): MeasuredResult =
    Activity.dhllLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Lower-level form of dhllLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param zPlus the exact count
 * @param zMinus the exact count
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun dhllLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, zPlus: Double, zMinus: Double, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.dhllLnGammaPropagate(value, stdDev, zPlus, zMinus, correlation)

/**
 * Call edh_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param a the measured input; a count takes Measured.exact
 * @param ba the measured input; a count takes Measured.exact
 * @param zPlus the measured input; a count takes Measured.exact
 * @param zMinus the measured input; a count takes Measured.exact
 * @param ionicStrength the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun edhLnGamma(a: Measured, ba: Measured, zPlus: Measured, zMinus: Measured, ionicStrength: Measured): MeasuredResult =
    Activity.edhLnGamma(a, ba, zPlus, zMinus, ionicStrength)

/**
 * Lower-level form of edhLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param zPlus the exact count
 * @param zMinus the exact count
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun edhLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, zPlus: Double, zMinus: Double, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.edhLnGammaPropagate(value, stdDev, zPlus, zMinus, correlation)

/**
 * Call davies_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param a the measured input; a count takes Measured.exact
 * @param zPlus the measured input; a count takes Measured.exact
 * @param zMinus the measured input; a count takes Measured.exact
 * @param ionicStrength the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun daviesLnGamma(a: Measured, zPlus: Measured, zMinus: Measured, ionicStrength: Measured): MeasuredResult =
    Activity.daviesLnGamma(a, zPlus, zMinus, ionicStrength)

/**
 * Lower-level form of daviesLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param zPlus the exact count
 * @param zMinus the exact count
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun daviesLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, zPlus: Double, zMinus: Double, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.daviesLnGammaPropagate(value, stdDev, zPlus, zMinus, correlation)

/**
 * Call pitzer_ln_gamma with measured inputs; the value has the bits of the plain call.
 * @param aPhi the measured input; a count takes Measured.exact
 * @param beta0 the measured input; a count takes Measured.exact
 * @param beta1 the measured input; a count takes Measured.exact
 * @param cPhi the measured input; a count takes Measured.exact
 * @param alpha the measured input; a count takes Measured.exact
 * @param zM the measured input; a count takes Measured.exact
 * @param zX the measured input; a count takes Measured.exact
 * @param nuM the measured input; a count takes Measured.exact
 * @param nuX the measured input; a count takes Measured.exact
 * @param molality the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun pitzerLnGamma(aPhi: Measured, beta0: Measured, beta1: Measured, cPhi: Measured, alpha: Measured, zM: Measured, zX: Measured, nuM: Measured, nuX: Measured, molality: Measured): MeasuredResult =
    Activity.pitzerLnGamma(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Lower-level form of pitzerLnGamma with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param zM the exact count
 * @param zX the exact count
 * @param nuM the exact count
 * @param nuX the exact count
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun pitzerLnGammaPropagate(value: DoubleArray, stdDev: DoubleArray, zM: Double, zX: Double, nuM: Double, nuX: Double, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.pitzerLnGammaPropagate(value, stdDev, zM, zX, nuM, nuX, correlation)

/**
 * Call pitzer_osmotic_coefficient with measured inputs; the value has the bits of the plain call.
 * @param aPhi the measured input; a count takes Measured.exact
 * @param beta0 the measured input; a count takes Measured.exact
 * @param beta1 the measured input; a count takes Measured.exact
 * @param cPhi the measured input; a count takes Measured.exact
 * @param alpha the measured input; a count takes Measured.exact
 * @param zM the measured input; a count takes Measured.exact
 * @param zX the measured input; a count takes Measured.exact
 * @param nuM the measured input; a count takes Measured.exact
 * @param nuX the measured input; a count takes Measured.exact
 * @param molality the measured input; a count takes Measured.exact
 * @return the result with standard deviation, gradient and warnings
 */
fun pitzerOsmoticCoefficient(aPhi: Measured, beta0: Measured, beta1: Measured, cPhi: Measured, alpha: Measured, zM: Measured, zX: Measured, nuM: Measured, nuX: Measured, molality: Measured): MeasuredResult =
    Activity.pitzerOsmoticCoefficient(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)

/**
 * Lower-level form of pitzerOsmoticCoefficient with arrays and a correlation matrix.
 * @param value the nominal values of the real inputs, in the order of the plain function
 * @param stdDev the standard deviations of the real inputs
 * @param zM the exact count
 * @param zX the exact count
 * @param nuM the exact count
 * @param nuX the exact count
 * @param correlation the correlation matrix, or null for the identity
 * @return the result with standard deviation, gradient and warnings
 */
fun pitzerOsmoticCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, zM: Double, zX: Double, nuM: Double, nuX: Double, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Activity.pitzerOsmoticCoefficientPropagate(value, stdDev, zM, zX, nuM, nuX, correlation)
