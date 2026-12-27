//! The new routine of the example. It adds in the same order as OLD_MEAN, so the results have the same bits.

/// Returns the total and the average of `x`.
pub fn new_mean(x: &[f64]) -> (f64, f64) {
    let mut total = 0.0;
    for v in x {
        total += *v;
    }
    let avg = total / x.len() as f64;
    (total, avg)
}
