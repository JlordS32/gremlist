use std::{env, fmt::Write, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=art");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let out = env::var("OUT_DIR").unwrap();
    let mut code = String::from("pub static BUILT_IN: &[(&str, &[(&str, &[u8])])] = &[\n");
    for theme in sorted(&Path::new(&root).join("art/themes")) {
        let id = theme.file_name().unwrap().to_str().unwrap().to_owned();
        writeln!(code, "({id:?}, &[").unwrap();
        for file in sorted(&theme) {
            let name = file.file_name().unwrap().to_str().unwrap().to_owned();
            writeln!(
                code,
                "({name:?}, include_bytes!({:?})),",
                file.display().to_string()
            )
            .unwrap();
        }
        code.push_str("]),\n");
    }
    code.push_str("];\n");
    fs::write(Path::new(&out).join("built_in.rs"), code).unwrap();

    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        let icon = Path::new(&out).join("icon.ico");
        image::open(Path::new(&root).join("art/icon.png"))
            .unwrap()
            .save(&icon)
            .unwrap();
        winresource::WindowsResource::new()
            .set_icon(icon.to_str().unwrap())
            .compile()
            .unwrap();
    }
}

fn sorted(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut items: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    items.sort();
    items
}
