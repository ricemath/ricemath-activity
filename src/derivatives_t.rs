//! Analytic temperature derivatives at fixed composition and excess enthalpy.
//!
//! Derived by the product and quotient rules from the model module docs; no source
//! text read (`read: none`, `locator: missing`). Structural r and q are fixed.
//! With a dot denoting d/dT, E_dot = -b/T^2 + e/T + f and exp(E)_dot=exp(E) E_dot.
//! Wilson: S_i=sum_j x_j Lambda_ij, S_dot_i=sum_j x_j Lambda_ij E_dot_ij;
//! ln_gamma_dot_i=-S_dot_i/S_i-sum_j (x_j Lambda_ji/S_j)(E_dot_ji-S_dot_j/S_j).
//! NRTL: G_dot_ij=-G_ij(alpha_dot_ij tau_ij+alpha_ij tau_dot_ij).
//! S_dot_j=sum_k x_k G_dot_kj, C_dot_j=sum_k x_k(tau_dot_kj G_kj+tau_kj G_dot_kj).
//! With r_j=C_j/S_j, r_dot_j=(C_dot_j-r_j S_dot_j)/S_j and w_ij=x_j G_ij/S_j,
//! ln_gamma_dot_i=r_dot_i+sum_j[w_dot_ij(tau_ij-r_j)+w_ij(tau_dot_ij-r_dot_j)].
//! UNIQUAC: theta is fixed, U_i=sum_j theta_j tau_ji;
//! ln_gamma_dot_i=-q_i[U_dot_i/U_i+sum_j(theta_j tau_ij/U_j)(E_dot_ij-U_dot_j/U_j)].
//! Finally hE=-R T^2 d(gE/(RT))/dT=-R T^2 sum_i x_i ln_gamma_dot_i, J/mol.
//! All x here are normalized; sums run in index order. Calculations and scratch are f64,
//! with one final rounding per result. Existing model functions are not called or changed.

use crate::error::{composition, finite, length, non_negative, positive, value};
use crate::{Error, Float, GAS_CONSTANT, Interaction};

fn stored(work: &[f64], i: usize) -> f64 { work.get(i).copied().unwrap_or(0.0) }
fn entry<T: Float>(v: &[T], i: usize) -> f64 { v.get(i).map_or(0.0, |v| v.to_f64()) }

pub(crate) fn wilson_sums<T: Float>(p: &Interaction<'_, T>, t:f64, x:&[T], s:f64, work:&mut [f64]) {
    for (i,w) in work.iter_mut().enumerate().take(x.len()) {
        let mut acc=0.0;
        for (j,&xj) in x.iter().enumerate(){acc+=(xj.to_f64()/s)*libm::exp(p.eval(i,j,t,libm::log(t)));}
        *w=acc;
    }
}
fn wilson_dot<T: Float>(p:&Interaction<'_, T>,t:f64,x:&[T],s:f64,work:&[f64],i:usize)->f64{
    let n=x.len();let mut acc=-stored(work,n+i)/stored(work,i);
    for (j,&xj) in x.iter().enumerate(){
        let weight=(xj.to_f64()/s)*libm::exp(p.eval(j,i,t,libm::log(t)))/stored(work,j);
        acc-=weight*(p.eval_dt(j,i,t)-stored(work,n+j)/stored(work,j));
    }acc
}
fn wilson_setup<T: Float>(p:&Interaction<'_, T>,t:T,x:&[T],work:&mut[f64])->Result<(f64,f64),Error>{
    let t=positive("t",t)?;let s=composition("x",x,p.count())?;
    length("work",work.len(),2*x.len(),false)?;
    wilson_sums(p,t,x,s,work);
    for (i,w) in work.iter_mut().skip(x.len()).take(x.len()).enumerate(){
        let mut acc=0.0;
        for(j,&xj) in x.iter().enumerate(){acc+=(xj.to_f64()/s)*libm::exp(p.eval(i,j,t,libm::log(t)))*p.eval_dt(i,j,t);}
        *w=acc;
    }Ok((t,s))
}
fn enthalpy<T: Float>(t:f64,x:&[T],s:f64,dot:impl Fn(usize)->f64)->Result<T,Error>{
    let mut acc=0.0;
    for (i,&xi) in x.iter().enumerate(){let derivative=dot(i);value::<f64>(derivative)?;acc+=(xi.to_f64()/s)*derivative;}
    value(((-GAS_CONSTANT*t)*t)*acc)
}
