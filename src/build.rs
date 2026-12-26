/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use std::env;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/heads/");

    let commit = run_git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let author_name = run_git(&["log", "-1", "--pretty=format:%an"]).unwrap_or_else(|| "unknown".into());
    let author_email = run_git(&["log", "-1", "--pretty=format:%ae"]).unwrap_or_else(|| "unknown".into());

    println!("cargo:rustc-env=GIT_COMMIT={commit}");
    println!("cargo:rustc-env=GIT_AUTHOR_NAME={author_name}");
    println!("cargo:rustc-env=GIT_AUTHOR_EMAIL={author_email}");

    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

        let png_dir = manifest_dir.join("images").join("iconPNG");
        let out_ico = out_dir.join("icon.ico");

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

        let file = File::create(&out_ico).expect("Failed to create icon.ico in OUT_DIR");
        icon_dir.write(file).expect("Failed to write icon.ico");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(out_ico.to_str().unwrap());

        res.set("FileDescription", "RustCode is a lightweight IDE for everyday tasks.");
        res.set("ProductName", "RustCode");
        let version = env::var("CARGO_PKG_VERSION").unwrap();
        res.set("FileVersion", &version);
        res.set("ProductVersion", &version);
        res.set("LegalCopyright", "Copyright © 2026. MIT License");
        res.set("OriginalFilename", "rustcode.exe");
        res.compile().expect("Windows resource compilation error");
    }
}

fn run_git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if output.status.success() {
        let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}
