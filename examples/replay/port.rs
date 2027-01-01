//! The Rust port of TINTERP (examples/replay/tinterp.f), used by the example and by the tests.
#![expect(
    unreachable_pub,
    reason = "The example and integration tests include this file as a private module, so its shared entry points must be pub within either parent."
)]
use ricemath_fortranio::capture::{Call, Data};

/// State of the port: the SAVE variable of the old routine.
pub struct Port {
    ilast: usize,
    /// When true, the port has one wrong branch: it holds the value at the ends instead of extrapolating.
    pub wrong_branch: bool,
}

impl Port {
    #[must_use]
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
        let (Some(&scale), Some(&ncall), Some(&last)) = (scale.first(), ncall.first(), xt.last())
        else {
            return vec![];
        };
        if n < 2 || yt.len() != n {
            return vec![];
        }
        let (mut y, mut iseg) = (Vec::new(), Vec::new());
        for &xk in &x {
            let mut i = self.ilast;
            let Some(&previous) = xt.get(i.saturating_sub(1)) else {
                return vec![];
            };
            if xk < previous {
                i = 1;
            }
            while i < n - 1 && xt.get(i).is_some_and(|v| xk > *v) {
                i += 1;
            }
            self.ilast = i;
            let Ok(segment) = i64::try_from(i) else {
                return vec![];
            };
            iseg.push(segment);
            let mut xe = xk;
            if self.wrong_branch && xk > last {
                xe = last;
            }
            let (Some(&x0), Some(&x1), Some(&y0), Some(&y1)) =
                (xt.get(i - 1), xt.get(i), yt.get(i - 1), yt.get(i))
            else {
                return vec![];
            };
            y.push(scale * (y0 + (y1 - y0) * (xe - x0) / (x1 - x0)));
        }
        vec![
            ("Y".to_string(), Data::Real(y)),
            ("ISEG".to_string(), Data::Int(iseg)),
            ("/TSTAT/NCALL".to_string(), Data::Int(vec![ncall + 1])),
        ]
    }
}
