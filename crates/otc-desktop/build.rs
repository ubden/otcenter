fn main() {
    #[cfg(windows)]
    {
        for file in ["otcenter.rc", "otcenter.manifest", "icon/otcenter.ico"] {
            println!("cargo:rerun-if-changed={file}");
        }
        let numbers = ["MAJOR", "MINOR", "PATCH"]
            .map(|n| std::env::var(format!("CARGO_PKG_VERSION_{n}")).unwrap());
        let macros = [
            format!("NUMBERS={},0", numbers.join(",")),
            format!("VERSION=\"{}\"", numbers.join(".")),
        ];
        embed_resource::compile("otcenter.rc", macros)
            .manifest_required()
            .unwrap();
    }
}
