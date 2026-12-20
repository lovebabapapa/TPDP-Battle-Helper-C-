use std::fs;
use std::path::{Path, PathBuf};

const SOURCE_ROOT: &str =
    r"P:\TPDP + SoD Installers (with translation patch)\4.0\TPDP-Battle-Helper-CN-Fixed";

/// Locate a folder that holds the original helper's `Config/` and `Resources/`
/// (a copy the user owns). The public repository does not commit those files;
/// local builds copy them in once and then work without the source folder.
fn find_source_root(manifest: &Path) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("TPDP_HELPER_SRC") {
        if !p.trim().is_empty() {
            candidates.push(PathBuf::from(p));
        }
    }
    candidates.push(PathBuf::from(SOURCE_ROOT));
    candidates.push(manifest.join("assets-source"));
    if let Some(parent) = manifest.parent() {
        candidates.push(parent.join("TPDP-Battle-Helper-CN-Fixed"));
    }
    for c in candidates {
        if c.join("Config").is_dir() && c.join("Resources").is_dir() {
            return Some(c);
        }
    }
    None
}

fn local_assets_present(manifest: &Path) -> bool {
    manifest.join("Config/AppSettings.toml").is_file()
        && manifest.join("Config/Puppets.xml").is_file()
        && manifest.join("Config/Skills.xml").is_file()
        && manifest.join("Resources/Types").is_dir()
        && manifest.join("Content/Map").is_dir()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TPDP_HELPER_SRC");
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let source = find_source_root(&manifest);

    // Directories copied as-is (relative to the original program folder and app/).
    let dirs = [
        ("Resources/Types", "Resources/Types", "type_"),
        ("Resources/Effectiveness", "Resources/Effectiveness", ""),
        ("Resources/UI", "Resources/UI", ""),
        ("Content/Map", "Content/Map", "Map"),
        ("Config", "Config", ""),
    ];

    let allowed_config = ["AppSettings.toml", "Puppets.xml", "Skills.xml"];
    let allowed_ui = ["background_blue.png", "map_unknown.png"];

    let mut copied: Vec<(String, String)> = Vec::new();

    if let Some(ref src_root) = source {
        for (rel_src, rel_dst, _prefix) in dirs {
            let src_dir = src_root.join(rel_src);
            let dst_dir = manifest.join(rel_dst);
            if let Err(e) = fs::create_dir_all(&dst_dir) {
                panic!("cannot create {}: {}", dst_dir.display(), e);
            }
            let entries = match fs::read_dir(&src_dir) {
                Ok(it) => it,
                Err(_) => continue,
            };
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file())
                .collect();
            files.sort();
            for p in files {
                let name = match p.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                let keep = match rel_src {
                    "Resources/Types" => {
                        name.starts_with("type_") && name.ends_with(".png")
                    }
                    "Resources/Effectiveness" => name.ends_with(".png"),
                    "Resources/UI" => allowed_ui.contains(&name.as_str()),
                    "Content/Map" => name.starts_with("Map") && name.ends_with(".png"),
                    "Config" => allowed_config.contains(&name.as_str()),
                    _ => false,
                };
                if !keep {
                    continue;
                }
                let dst = dst_dir.join(&name);
                fs::copy(&p, &dst)
                    .unwrap_or_else(|e| panic!("copy {} -> {} failed: {}", p.display(), dst.display(), e));
                copied.push((p.to_string_lossy().to_string(), format!("{}/{}", rel_dst, name)));
            }
        }
    } else if local_assets_present(&manifest) {
        println!(
            "cargo:warning=Original asset source folder not found; using the local assets already present in the project."
        );
    } else {
        println!(
            "cargo:warning=Original game/helper assets were not found. The program will build, but data, icons and maps will be empty. Copy Config/, Resources/ and Content/ from the original helper you own into the project folder, or set TPDP_HELPER_SRC to its folder, or run scripts/prepare-assets.ps1 -Source <folder>."
        );
    }

    if copied.is_empty() {
        // Nothing new was copied (for example the source folder is missing one
        // directory); keep the existing CREDITS.md untouched.
        return;
    }

    // Write CREDITS.md with every original file that was brought into the project.
    let mut credits = String::new();
    credits.push_str(
        "This build contains the original game's own files, for the private use of the person who owns the game, on their own computer. It must not be shared or published.\n\n",
    );
    credits.push_str("# Credits / 来源说明\n\n");
    credits.push_str(
        "下面这些文件来自原版 `TPDP Battle Helper (CN-Fixed)` 安装目录，仅复制到本项目中供所有者在本机私用：\n\n",
    );
    for (src, dst) in &copied {
        credits.push_str(&format!("- `{}`  \n  ← `{}`\n", dst, src));
    }
    credits.push_str(
        "\n中文字体使用 Windows 系统自带的 `C:\\Windows\\Fonts\\simhei.ttf`（黑体），没有复制进项目。\n\n",
    );
    credits.push_str(
        "规则、地址与数值来自对原版 `TPDP Battle Helper.dll` 的反编译阅读（ILSpy），以及原版 `Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`。\n",
    );
    let credits_path = manifest.join("CREDITS.md");
    let _ = fs::write(&credits_path, credits);
}
