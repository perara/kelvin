use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    drop_the_pdb_of_debug_builds();
    println!("cargo:rerun-if-changed=../../build/drop_pdb.rs");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=KELVIN_BUILD_GUARD");
    println!("cargo:rustc-env=KELVIN_ENGINE_SOURCE_HASH={:016x}", source_hash(Path::new("src")));
    let font = std::fs::read_to_string("src/font/newstroke_font.txt").unwrap();
    const PAGE: usize = 64;
    let mut packed = Vec::new();
    let mut offsets = vec![0];
    let mut lines = font.lines().peekable();
    while lines.peek().is_some() {
        let page = lines.by_ref().take(PAGE).collect::<Vec<_>>().join("\n");
        packed.extend(miniz_oxide::deflate::compress_to_vec(page.as_bytes(), 6));
        offsets.push(packed.len());
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("stroke.bin"), packed).unwrap();
    std::fs::write(out.join("stroke.rs"), format!("const PAGE: usize = {PAGE};\nconst GLYPHS: usize = {};\nconst PAGES: &[usize] = &{offsets:?};", font.lines().count())).unwrap();
    let Some(guard) = std::env::var_os("KELVIN_BUILD_GUARD") else { return };
    if !Path::new(&guard).exists() {
        return;
    }
    let build_directory = out.ancestors().nth(4).expect("OUT_DIR lies four levels below the build directory");
    let run = Command::new("python").arg(&guard).arg(build_directory).output().expect("the build guard needs python on the path");
    if !run.status.success() {
        panic!("{}", String::from_utf8_lossy(&run.stdout));
    }
}

fn source_hash(root: &Path) -> u64 {
    let mut files = Vec::new();
    collect(root, &mut files);
    files.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        let content = std::fs::read(&file).unwrap_or_default();
        for byte in name.bytes().chain([0]).chain(content).chain([0]) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}

include!("../../build/drop_pdb.rs");
