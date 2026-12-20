fn main() {
    let dir = std::env::var("ENGINE_LIB_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=ENGINE_LIB_DIR");
    println!("cargo:rerun-if-changed={dir}/libengine.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=engine");
}
