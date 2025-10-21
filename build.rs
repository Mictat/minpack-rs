fn main() {
    // Tell rustc where to find the .lib file
    println!("cargo:rustc-link-search=native=dep");
    // Tell rustc to link the static library (omit the 'lib' prefix and extension)
    println!("cargo:rustc-link-lib=static=cminpack_s");
}
