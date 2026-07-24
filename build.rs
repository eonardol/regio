use std::process::Command;
use std::fs;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=po");
    
    let locales = ["it", "es", "fr", "de", "pt"];
    for locale in locales.iter() {
        let po_path = format!("po/{}.po", locale);
        let mo_dir = format!("data/locale/{}/LC_MESSAGES", locale);
        let mo_path = format!("{}/regio.mo", mo_dir);
        
        let _ = fs::create_dir_all(&mo_dir);
        let _ = Command::new("msgfmt")
            .arg(&po_path)
            .arg("-o")
            .arg(&mo_path)
            .status();
    }
}
