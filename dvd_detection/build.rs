
// fn main() {
    // println!("cargo:rustc-link-lib=Advapi32");
// }
// This is the build.rs file? It links libraries with println?
// Cargo runs build.rs before linking your program. 
// The println! line emits a Cargo instruction telling the linker to include Advapi32.lib. 
// Then run cargo clean followed by cargo build.
fn main() {
    println!("cargo:rustc-link-lib=Advapi32");
}