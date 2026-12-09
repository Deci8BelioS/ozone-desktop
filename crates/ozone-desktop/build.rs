fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = "../../app_icon.ico";
        println!("cargo:rerun-if-changed={icon}");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon);
        res.set("InternalName", "ozone-desktop.exe");
        res.set("OriginalFilename", "ozone-desktop.exe");
        res.set("ProductName", "Ozone Desktop");
        res.set("FileDescription", "Ozone Desktop");
        res.set("CompanyName", "DeciBelioS With ChatGPT");
        res.set("LegalCopyright", "Copyright © 2026");
        res.set(
            "Comments",
            "Software alternativo en rust para controlar teclado Ozone BattleRoyale",
        );
        res.compile()
            .expect("could not compile Windows executable resources");
    }
}
