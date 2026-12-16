/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

fn main() {
    // Фон экрана загрузки: images/start_background.(png|jpg|jpeg|bmp). Нет файла - экран без картинки.
    println!("cargo:rerun-if-changed=images");
    let mut data: Vec<u8> = Vec::new();
    for ext in ["png", "jpg", "jpeg", "bmp"] {
        if data.is_empty() {
            if let Ok(b) = std::fs::read(format!("images/start_background.{ext}")) {
                data = b;
            }
        }
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("start_background.bin");
    std::fs::write(out, data).expect("start_background");

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-changed=images/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("images/icon.ico");

        res.set("FileDescription", "Легковесная IDE для повседневных задач. Не требует обучения");
        res.set("LegalCopyright", "MIT");

        res.compile().expect("Не удалось вшить ресурсы");
    }
}