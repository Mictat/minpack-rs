use crate::cminpack_bindings::hybrd as minpack_hybrd;
use std::ffi::{c_int, c_void};
use thiserror::Error;

extern "C" fn f_wrapper(
    p: *mut c_void,
    n: c_int,
    x: *const f64,
    fvec: *mut f64,
    _iflag: c_int,
) -> c_int {
    unsafe {
        let f_ref_ptr = p as *mut &mut dyn FnMut(&[f64], &mut [f64]) -> i32;
        let f = &mut **f_ref_ptr;
        let xs = std::slice::from_raw_parts(x, n as usize);
        let ys = std::slice::from_raw_parts_mut(fvec, n as usize);
        f(xs, ys)
    }
}

/// The function to minimize:
///
/// f(x: &\[f64\], f: &mut \[f64\]) -> i32
///
/// - x: This is a read-only slice of the current parameter vector x that the solver is trying.
/// - f: This is the output buffer for the residuals fvec. You fill this array with the function values you want to drive to zero.
/// - returns: A status code. Return 0 unless you want to interrupt the solver early.
pub fn hybrd<F>(mut f: F, x0: &mut [f64], tol: f64) -> Result<Vec<f64>, FSolveError>
where
    F: FnMut(&[f64], &mut [f64]) -> i32,
{
    let n = x0.len() as i32;
    let mut fvec = vec![0.0; n as usize];
    let mut nfev: i32 = 0;

    // allocate workspace
    let ldfjac = n;
    let lr = n * (n + 1) / 2;
    let mut fjac = vec![0.0; (ldfjac * n) as usize];
    let mut r = vec![0.0; lr as usize];
    let mut qtf = vec![0.0; n as usize];
    let mut wa1 = vec![0.0; n as usize];
    let mut wa2 = vec![0.0; n as usize];
    let mut wa3 = vec![0.0; n as usize];
    let mut wa4 = vec![0.0; n as usize];
    let mut diag = vec![1.0; n as usize];

    // configuration defaults
    let maxfev = 200 * (n + 1);
    let ml = n - 1;
    let mu = n - 1;
    let epsfcn = 1e-16;
    let mode = 2; // user-supplied scaling via diag
    let factor = 100.0;
    let nprint = 0;

    // closure pointer dance
    let mut f_ref: &mut dyn FnMut(&[f64], &mut [f64]) -> i32 = &mut f;
    let p = &mut f_ref as *mut _ as *mut c_void;

    let info = unsafe {
        minpack_hybrd(
            Some(f_wrapper),
            p,
            n,
            x0.as_mut_ptr(),
            fvec.as_mut_ptr(),
            tol,
            maxfev,
            ml,
            mu,
            epsfcn,
            diag.as_mut_ptr(),
            mode,
            factor,
            nprint,
            &mut nfev,
            fjac.as_mut_ptr(),
            ldfjac,
            r.as_mut_ptr(),
            lr,
            qtf.as_mut_ptr(),
            wa1.as_mut_ptr(),
            wa2.as_mut_ptr(),
            wa3.as_mut_ptr(),
            wa4.as_mut_ptr(),
        )
    };

    if info == 1 {
        Ok(x0.to_vec())
    } else {
        Err(FSolveError::from_i32(info))
    }
}

#[derive(Debug, Clone, Copy, Error)]
pub enum FSolveError {
    #[error("Improper input parameters were entered.")]
    ImproperInput,
    #[error("The solution converged.")]
    SolutionConverged,
    #[error("The number of calls to function has reached maxfev")]
    ReachedMaxfev,
    #[error("xtol is too small, no further improvement in the approximate\n solution is possible.")]
    XtolTooSmall,
    #[error(
        "The iteration is not making good progress, as measured by the improvement from the last five Jacobian evaluations"
    )]
    NotMakingGoodProgressJac,
    #[error(
        "The iteration is not making good progress, as measured by the improvement from the last ten iterations."
    )]
    NotMakingGoodProgressIter,
}
impl FSolveError {
    fn from_i32(info: i32) -> Self {
        match info {
            0 => FSolveError::ImproperInput,
            1 => FSolveError::SolutionConverged,
            2 => FSolveError::ReachedMaxfev,
            3 => FSolveError::XtolTooSmall,
            4 => FSolveError::NotMakingGoodProgressJac,
            5 => FSolveError::NotMakingGoodProgressIter,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fsolve() {
        let mut x0 = [1.0, 1.0];
        let res = hybrd(
            |x, f| {
                // println!("Callback called with n = {}", n);
                f[0] = x[0].powi(2) + x[1] - 37.0;
                f[1] = x[0] - x[1].powi(2) - 5.0;
                0
            },
            &mut x0,
            1e-8,
        );

        match res {
            Ok(sol) => println!("Solution: {:?}", sol),
            Err(code) => println!("Solver failed with code {}", code),
        }
    }

    #[test]
    fn test_callback() {
        #[allow(unused_variables)]
        extern "C" fn cb(
            p: *mut std::ffi::c_void,
            n: i32,
            x: *const f64,
            fvec: *mut f64,
            _iflag: i32,
        ) -> i32 {
            unsafe {
                let xs = std::slice::from_raw_parts(x, n as usize);
                let ys = std::slice::from_raw_parts_mut(fvec, n as usize);
                for i in 0..n as usize {
                    ys[i] = xs[i] * 2.0;
                }
            }
            0
        }

        let x = [1.0, 2.0];
        let mut fvec = [0.0, 0.0];
        let p: *mut std::ffi::c_void = std::ptr::null_mut();

        let _ = cb(p, 2, x.as_ptr(), fvec.as_mut_ptr(), 1);
        assert_eq!(fvec, [2.0, 4.0]);
    }
}
