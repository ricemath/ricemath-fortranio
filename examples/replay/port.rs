//! The Rust port of TINTERP (examples/replay/tinterp.f), used by the example and by the tests.
#![cfg_attr(
    not(test),
    expect(
        clippy::indexing_slicing,
        reason = "the port keeps the array indexing of the Fortran routine"
    )
)]
#![expect(
    unreachable_pub,
    reason = "the example and the tests include this file as a module"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]
use ricemath_fortranio::capture::{Call, Data};

/// State of the port: the SAVE variable of the old routine.
pub struct Port {
    ilast: usize,
    /// When true, the port has one wrong branch: it holds the value at the ends instead of extrapolating.
    pub wrong_branch: bool,
}

impl Port {
    pub fn new(wrong_branch: bool) -> Self {
        Port {
            ilast: 1,
            wrong_branch,
        }
    }

    /// Gets the inputs of a recorded call and returns the outputs by name.
    pub fn call(&mut self, c: &Call) -> Vec<(String, Data)> {
        let get = |n: &str| {
            c.args
                .iter()
                .find(|a| a.name == n)
                .and_then(|a| a.before_data().ok())
        };
        let (Some(Data::Real(xt)), Some(Data::Real(yt)), Some(Data::Real(x))) =
            (get("XT"), get("YT"), get("X"))
        else {
            return vec![];
        };
        let Some(Data::Real(scale)) = get("/TSTAT/SCALE") else {
            return vec![];
        };
        let Some(Data::Int(ncall)) = get("/TSTAT/NCALL") else {
            return vec![];
        };
        let n = xt.len();
        let (mut y, mut iseg) = (Vec::new(), Vec::new());
        for &xk in &x {
            let mut i = self.ilast;
            if xk < xt[i - 1] {
                i = 1;
            }
            while i < n - 1 && xk > xt[i] {
                i += 1;
            }
            self.ilast = i;
            iseg.push(i as i64);
            let mut xe = xk;
            if self.wrong_branch && xk > xt[n - 1] {
                xe = xt[n - 1];
            }
            y.push(
                scale[0]
                    * (yt[i - 1] + (yt[i] - yt[i - 1]) * (xe - xt[i - 1]) / (xt[i] - xt[i - 1])),
            );
        }
        vec![
            ("Y".to_string(), Data::Real(y)),
            ("ISEG".to_string(), Data::Int(iseg)),
            ("/TSTAT/NCALL".to_string(), Data::Int(vec![ncall[0] + 1])),
        ]
    }
}
