//! Gives the shared library a name that does not depend on where it was built.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let var = |name| std::env::var(name).unwrap_or_default();
    let major = var("CARGO_PKG_VERSION_MAJOR");
    match var("CARGO_CFG_TARGET_OS").as_str() {
        // By default this is the absolute path of the build folder, and programs can only load
        // the library from there. With @rpath, the program says where to look.
        "macos" => println!(
            "cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libiban_validation_c.dylib"
        ),
        // A program linked with one major version never loads another one.
        "linux" => {
            println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libiban_validation_c.so.{major}")
        }
        _ => {}
    }
}
