/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-changed=images/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("images/icon/icon.ico");

        res.set("FileDescription", "Легковесная IDE для повседневных задач. Не требует обучения");
        res.set("LegalCopyright", "MIT");

        res.compile().expect("Не удалось вшить ресурсы");
    }
}