// Android 15+ na telefonach ze stronami pamięci 16 KB wymaga bibliotek wyrównanych do 16 KB
// (inaczej ostrzeżenie „isn't 16 KB-compatible”, a w przyszłości odmowa uruchomienia).
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
}
