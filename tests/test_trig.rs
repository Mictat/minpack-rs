// use minpack_ex::fsolve;

// // Trigonometric System

// #[test]
// fn test_trig() -> Result<(), Box<dyn std::error::Error>> {
//     let mut x0 = [-1.2, 3.0, 1.0, -2.0];
//     let tol = 1e-8;

//     // system agnositic to dimensions
//     let res = fsolve(
//         |x, f| {
//             let n = x.len();
//             // Precompute sum of cos(x_j)
//             let sum_cos: f64 = x.iter().map(|&xi| xi.cos()).sum();
//             for (i, (&xi, fi)) in x.iter().zip(f.iter_mut()).enumerate() {
//                 let i1 = (i + 1) as f64; // index i starting from 1, as in the definition
//                 *fi = (n as f64) - sum_cos + i1 * (1.0 - xi.cos()) - xi.sin();
//             }
//             0
//         },
//         &mut x0,
//         tol,
//     );
//     println!("{:?}", res);
//     assert!(res.is_ok());
//     let res = res.unwrap();
//     let expected = vec![0.0, 0.0, 0.0, 0.0];
//     assert_eq!(res, expected);
//     Ok(())
// }
