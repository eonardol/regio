use std::path::Path;
use std::process::Command;

fn main() {
    let po_dir = Path::new("po");
    let locale_dir = Path::new("data/locale");

    for entry in std::fs::read_dir(po_dir).expect("Cannot read po/ directory") {
        let entry = entry.expect("Cannot read directory entry");
        let path = entry.path();
        if path.extension().map_or(false, |e| e == "po") {
            let lang = path.file_stem().unwrap().to_str().unwrap();
            let mo_dir = locale_dir.join(lang).join("LC_MESSAGES");
            std::fs::create_dir_all(&mo_dir).expect("Cannot create mo directory");
            let mo_path = mo_dir.join("regio.mo");

            let status = Command::new("msgfmt")
                .arg("-o")
                .arg(&mo_path)
                .arg(&path)
                .status()
                .expect("msgfmt not found — install gettext");
            if !status.success() {
                panic!("msgfmt failed for {}", path.display());
            }
            println!("cargo::rerun-if-changed={}", path.display());
        }
    }
}
