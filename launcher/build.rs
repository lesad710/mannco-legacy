fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let obj = format!("{}/assets/app_icon.o", dir.replace('\\', "/"));
        println!("cargo:rustc-link-arg-bins={}", obj);
        println!("cargo:rerun-if-changed=assets/app_icon.o");
        println!("cargo:rerun-if-changed=assets/app_icon.png");
        println!("cargo:rerun-if-changed=assets/steam_api_goldberg.dll");
        println!("cargo:rerun-if-changed=assets/xinput1_4.dll");
        println!("cargo:rerun-if-changed=assets/mcl_gc.dll");
        println!("cargo:rerun-if-changed=assets/mcl_launch.exe");
    } else {
        println!("cargo:rerun-if-changed=assets/linux/libsteam_api.so");
    }
}
