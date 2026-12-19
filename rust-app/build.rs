fn main() {
    // Unoptimized Leptos view builders retain large temporaries until mount.
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32")
        && std::env::var("PROFILE").as_deref() == Ok("debug")
    {
        println!("cargo:rustc-link-arg=-zstack-size=8388608");
    }
}
