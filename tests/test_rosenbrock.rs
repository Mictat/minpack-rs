use minpack_rs::hybrd;

// Simple 2D Rosenbrock System
// f1​(x,y)=10(y−x^2)
// f2​(x,y)=1−x

#[test]
fn test_rosenbrock() -> Result<(), Box<dyn std::error::Error>> {
    let mut x0 = [-1.2, 3.0];
    let tol = 1e-8;
    let res = hybrd(
        |x, f| {
            let x0 = x[0];
            let x1 = x[1];
            f[0] = 10.0 * (x1 - x0.powi(2));
            f[1] = 1.0 - x0;
            0
        },
        &mut x0,
        tol,
    );
    println!("{:?}", res);
    assert!(res.is_ok());
    let res = res.unwrap();
    let expected = vec![1.0, 1.0];
    assert_eq!(res, expected);
    Ok(())
}
