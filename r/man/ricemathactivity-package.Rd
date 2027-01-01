\name{ricemathactivity-package}
\docType{package}
\alias{ricemathactivity-package}
\alias{interaction_table}
\alias{unifac_groups}
\alias{library_version}
\alias{margules_ln_gamma}
\alias{margules_ln_gamma_f32}
\alias{margules_gibbs_excess}
\alias{margules_gibbs_excess_f32}
\alias{margules_ln_gamma_dx}
\alias{margules_ln_gamma_dx_f32}
\alias{margules_stability}
\alias{margules_stability_f32}
\alias{van_laar_ln_gamma}
\alias{van_laar_ln_gamma_f32}
\alias{van_laar_gibbs_excess}
\alias{van_laar_gibbs_excess_f32}
\alias{van_laar_ln_gamma_dx}
\alias{van_laar_ln_gamma_dx_f32}
\alias{van_laar_stability}
\alias{van_laar_stability_f32}
\alias{wilson_ln_gamma}
\alias{wilson_ln_gamma_f32}
\alias{wilson_gibbs_excess}
\alias{wilson_gibbs_excess_f32}
\alias{nrtl_ln_gamma}
\alias{nrtl_ln_gamma_f32}
\alias{nrtl_gibbs_excess}
\alias{nrtl_gibbs_excess_f32}
\alias{nrtl_ln_gamma_dn}
\alias{nrtl_ln_gamma_dn_f32}
\alias{uniquac_ln_gamma}
\alias{uniquac_ln_gamma_f32}
\alias{uniquac_gibbs_excess}
\alias{uniquac_gibbs_excess_f32}
\alias{uniquac_ln_gamma_dn}
\alias{uniquac_ln_gamma_dn_f32}
\alias{regular_ln_gamma}
\alias{regular_ln_gamma_f32}
\alias{regular_gibbs_excess}
\alias{regular_gibbs_excess_f32}
\alias{regular_ln_gamma_dn}
\alias{regular_ln_gamma_dn_f32}
\alias{regular_flory_huggins_ln_gamma}
\alias{regular_flory_huggins_ln_gamma_f32}
\alias{regular_flory_huggins_gibbs_excess}
\alias{regular_flory_huggins_gibbs_excess_f32}
\alias{regular_flory_huggins_ln_gamma_dn}
\alias{regular_flory_huggins_ln_gamma_dn_f32}
\alias{unifac_work_len}
\alias{unifac_work_len_f32}
\alias{unifac_ln_gamma}
\alias{unifac_ln_gamma_f32}
\alias{unifac_gibbs_excess}
\alias{unifac_gibbs_excess_f32}
\alias{unifac_dortmund_ln_gamma}
\alias{unifac_dortmund_ln_gamma_f32}
\alias{unifac_dortmund_gibbs_excess}
\alias{unifac_dortmund_gibbs_excess_f32}
\alias{bubble_pressure}
\alias{bubble_pressure_f32}
\alias{dew_pressure}
\alias{dew_pressure_f32}
\alias{dhll_ln_gamma}
\alias{dhll_ln_gamma_f32}
\alias{edh_ln_gamma}
\alias{edh_ln_gamma_f32}
\alias{davies_ln_gamma}
\alias{davies_ln_gamma_f32}
\alias{pitzer_ln_gamma}
\alias{pitzer_ln_gamma_f32}
\alias{pitzer_osmotic_coefficient}
\alias{pitzer_osmotic_coefficient_f32}
\alias{wilson_ln_gamma_dn}
\alias{wilson_ln_gamma_dn_f32}
\alias{wilson_ln_gamma_dt}
\alias{wilson_ln_gamma_dt_f32}
\alias{wilson_excess_enthalpy}
\alias{wilson_excess_enthalpy_f32}
\alias{nrtl_ln_gamma_dt}
\alias{nrtl_ln_gamma_dt_f32}
\alias{nrtl_excess_enthalpy}
\alias{nrtl_excess_enthalpy_f32}
\alias{uniquac_ln_gamma_dt}
\alias{uniquac_ln_gamma_dt_f32}
\alias{uniquac_excess_enthalpy}
\alias{uniquac_excess_enthalpy_f32}
\alias{unifac_dt_work_len}
\alias{unifac_dn_work_len}
\alias{unifac_ln_gamma_dt}
\alias{unifac_ln_gamma_dn}
\alias{unifac_excess_enthalpy}
\alias{unifac_dortmund_ln_gamma_dt}
\alias{unifac_dortmund_ln_gamma_dn}
\alias{unifac_dortmund_excess_enthalpy}
\title{Activity coefficients and vapour-liquid equilibrium}
\description{
Functions over the C library of ricemath-activity.
The README of the package lists each function with its inputs, units and result.
A name that ends in \code{_f32} computes in single precision.
}
\usage{
interaction_table(n, a, b, e = numeric(), f = numeric())
unifac_groups(n, m, r, q, main, nu)
library_version()

margules_ln_gamma(a12, a21, x1)
margules_gibbs_excess(a12, a21, x1)
margules_ln_gamma_dx(a12, a21, x1)
margules_stability(a12, a21, x1)
van_laar_ln_gamma(a12, a21, x1)
van_laar_gibbs_excess(a12, a21, x1)
van_laar_ln_gamma_dx(a12, a21, x1)
van_laar_stability(a12, a21, x1)

wilson_ln_gamma(lambda, t, x)
wilson_gibbs_excess(lambda, t, x)
nrtl_ln_gamma(tau, alpha, t, x)
nrtl_gibbs_excess(tau, alpha, t, x)
nrtl_ln_gamma_dn(tau, alpha, t, x)
uniquac_ln_gamma(r, q, tau, t, x)
uniquac_gibbs_excess(r, q, tau, t, x)
uniquac_ln_gamma_dn(r, q, tau, t, x)
regular_ln_gamma(v, delta, t, x)
regular_gibbs_excess(v, delta, t, x)
regular_ln_gamma_dn(v, delta, t, x)
regular_flory_huggins_ln_gamma(v, delta, t, x)
regular_flory_huggins_gibbs_excess(v, delta, t, x)
regular_flory_huggins_ln_gamma_dn(v, delta, t, x)
wilson_ln_gamma_dn(lambda, t, x)
wilson_ln_gamma_dt(lambda, t, x)
wilson_excess_enthalpy(lambda, t, x)
nrtl_ln_gamma_dt(tau, alpha, t, x, alpha_dt)
nrtl_excess_enthalpy(tau, alpha, t, x, alpha_dt)
uniquac_ln_gamma_dt(r, q, tau, t, x)
uniquac_excess_enthalpy(r, q, tau, t, x)
unifac_work_len(n, g)
unifac_dt_work_len(g)
unifac_dn_work_len(g)
unifac_ln_gamma_dt(groups, psi, t, x)
unifac_ln_gamma_dn(groups, psi, t, x)
unifac_excess_enthalpy(groups, psi, t, x)
unifac_dortmund_ln_gamma_dt(groups, psi, t, x)
unifac_dortmund_ln_gamma_dn(groups, psi, t, x)
unifac_dortmund_excess_enthalpy(groups, psi, t, x)
unifac_ln_gamma(groups, psi, t, x)
unifac_gibbs_excess(groups, psi, t, x)
unifac_dortmund_ln_gamma(groups, psi, t, x)
unifac_dortmund_gibbs_excess(groups, psi, t, x)

bubble_pressure(psat, x, ln_gamma)
dew_pressure(psat, y, ln_gamma)

dhll_ln_gamma(a, z_plus, z_minus, ionic_strength)
edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)
davies_ln_gamma(a, z_plus, z_minus, ionic_strength)
pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x,
  molality)
pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x,
  nu_m, nu_x, molality)
}
\arguments{
\item{n, m}{Numbers of components and main groups.}
\item{a, b, e, f}{Interaction coefficients: \code{a} and \code{e} have no
  unit, \code{b} is in K, \code{f} in 1/K. In the electrolyte functions
  \code{a} is the Debye-Hueckel constant.}
\item{r, q}{Size and surface numbers, no unit.}
\item{main}{Main group of each subgroup, counted from 0.}
\item{nu}{Count of each subgroup in each component, one component per row.}
\item{a12, a21}{Fitted constants of a pair, no unit.}
\item{x1}{Mole fraction of component 1.}
\item{lambda, tau, psi}{Tables from \code{interaction_table}.}
\item{alpha}{NRTL non-randomness numbers.}
\item{alpha_dt}{Change of each \code{alpha} with temperature, in 1/K.}
\item{t}{Temperature in K.}
\item{x, y}{Liquid and vapour mole amounts.}
\item{v}{Molar volumes in m^3/mol.}
\item{delta}{Solubility parameters in Pa^(1/2).}
\item{g}{Number of subgroups.}
\item{groups}{Groups from \code{unifac_groups}.}
\item{psat}{Vapour pressures of the pure components, in any pressure unit.}
\item{ln_gamma}{A function of the mole fractions that returns one logarithm
  of the activity coefficient for each component.}
\item{z_plus, z_minus, z_m, z_x}{Charge numbers.}
\item{ionic_strength, molality}{In mol/kg.}
\item{ba}{Product of the Debye-Hueckel B and the ion size.}
\item{a_phi, beta0, beta1, c_phi}{Pitzer constants.}
\item{nu_m, nu_x}{Numbers of ions in one formula of the salt.}
}
\value{
Numbers with no unit, except temperature derivatives in 1/K, excess enthalpy
in J/mol, and pressures in the unit of \code{psat}. UNIFAC composition
derivatives are matrices of \code{sum(x) * d ln gamma_i / d N_j}, with
component \code{i} in rows and component \code{j} in columns. A rejected input is an error of class
\code{ricemath_activity_error}.
}
