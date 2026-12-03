use ricemath_activity::{bubble_pressure, dew_pressure};
macro_rules! run { ($t:ty, $fmt:literal) => {
    for amount in [0.25, 0.75] {
        let psat: [$t; 2] = [20.0, 80.0];
        let x: [$t; 2] = [amount, 1.0 - amount];
        let mut fractions = [0.0; 2];
        for dew in [false, true] {
            let pressure = if dew { dew_pressure(&psat,&x,|_,lg| {lg.fill(0.0);Ok(())},&mut [0.0;2],&mut fractions) }
                else { bubble_pressure(&psat,&x,|_,lg| {lg.fill(0.0);Ok(())},&mut fractions) }.unwrap();
            println!(concat!("{} {} {} ", $fmt, " ", $fmt, " ", $fmt), stringify!($t), amount, dew, pressure.to_bits(), fractions[0].to_bits(), fractions[1].to_bits());
        }
    }
}; }
fn main() {run!(f64,"{:016x}");run!(f32,"{:08x}");}
