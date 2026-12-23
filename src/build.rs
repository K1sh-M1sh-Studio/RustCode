/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use std::env;
use std::fs::{self, File};
use std::path::PathBuf;

fn main() {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let png_dir = manifest_dir.join("images").join("iconPNG");
        let out_ico = manifest_dir.join("images").join("icon.ico");

        let mut layers = Vec::new();

        for entry in fs::read_dir(&png_dir).expect("The folder images/iconPNG was not found.") {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) == Some("png") {
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                if stem.starts_with("icon") && !stem.contains('@') {
                    if let Ok(img) = image::open(&path) {
                        let (w, h) = (img.width(), img.height());
                        if w == h && matches!(w, 16 | 24 | 32 | 48 | 64 | 128 | 256) {
                            println!("cargo:rerun-if-changed={}", path.display());
                            layers.push((w, img.into_rgba8()));
                        }
                    }
                }
            }
        }

        assert!(!layers.is_empty(), "There are no PNG icons in {:?}!", png_dir);
        layers.sort_by_key(|(w, _)| *w);

        let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
        for (w, rgba) in layers {
            let icon_image = ico::IconImage::from_rgba_data(w, w, rgba.into_raw());
            icon_dir.add_entry(
                ico::IconDirEntry::encode(&icon_image).expect("ICO encoding error"),
            );
        }

        let file = File::create(&out_ico).expect("Failed to create images/icon.ico");
        icon_dir.write(file).expect("Failed to write images/icon.ico");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(out_ico.to_str().unwrap());
        res.compile().expect("Windows resource compilation error");
    }
}