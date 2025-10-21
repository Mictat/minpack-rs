### CMinpack

The dependancy here is [cminpack](https://github.com/devernay/cminpack), which is a rewrite of the original fortran `minpack` in c (its easier to bind c packages). The cminpack library was built locally using cmake in windows. Bindings are generated using [bindgen](https://github.com/rust-lang/rust-bindgen).

Reference is:
```latex
@misc{cminpack,
  title={C/C++ Minpack},
  author={Devernay, Fr{\'e}d{\'e}ric},
  year={2007},
  howpublished = "\url{http://devernay.github.io/cminpack}",
}
```

