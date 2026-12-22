// Port of KiCad 10.0.8 kicad/project_tree_pane.cpp (s_allowedExtensionsToList, GetFileExt, addItemToProjectTree,
// ReCreateTreePrj, onExpand), kicad/project_tree.cpp (OnCompareItems) and kicad/tree_file_type.h.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::RegexSet;
use serde::Serialize;

use super::platform::is_hidden;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    LegacyProject,
    JsonProject,
    LegacySchematic,
    SexprSchematic,
    LegacyPcb,
    SexprPcb,
    Gerber,
    GerberJobFile,
    Html,
    Pdf,
    Txt,
    Md,
    Net,
    NetSpice,
    Unknown,
    Directory,
    CmpLink,
    Report,
    FpPlace,
    Drill,
    DrillNc,
    DrillXnc,
    Svg,
    Csv,
    DrawingSheet,
    FootprintFile,
    SchematicLibfile,
    SexprSymbolLibFile,
    DesignRules,
    ZipArchive,
    JobsetFile,
}

pub fn kind_extension(kind: FileKind) -> Option<&'static str> {
    KIND_EXTENSIONS.iter().find(|(k, _)| *k == kind).map(|(_, extension)| *extension)
}

const KIND_EXTENSIONS: &[(FileKind, &str)] = &[
    (FileKind::LegacyProject, "pro"),
    (FileKind::JsonProject, "kicad_pro"),
    (FileKind::LegacySchematic, "sch"),
    (FileKind::SexprSchematic, "kicad_sch"),
    (FileKind::LegacyPcb, "brd"),
    (FileKind::SexprPcb, "kicad_pcb"),
    (FileKind::Gerber, r"(gbr|gko|pho|(g[tb][alops])|(gm?\d\d*)|(gp[tb]))"),
    (FileKind::GerberJobFile, "gbrjob"),
    (FileKind::Html, "html"),
    (FileKind::Pdf, "pdf"),
    (FileKind::Txt, "txt"),
    (FileKind::Md, "md"),
    (FileKind::Net, "net"),
    (FileKind::NetSpice, "cir"),
    (FileKind::CmpLink, "cmp"),
    (FileKind::Report, "rpt"),
    (FileKind::FpPlace, "pos"),
    (FileKind::Drill, "drl"),
    (FileKind::DrillNc, "nc"),
    (FileKind::DrillXnc, "xnc"),
    (FileKind::Svg, "svg"),
    (FileKind::Csv, "csv"),
    (FileKind::DrawingSheet, "kicad_wks"),
    (FileKind::FootprintFile, "kicad_mod"),
    (FileKind::SchematicLibfile, "lib"),
    (FileKind::SexprSymbolLibFile, "kicad_sym"),
    (FileKind::DesignRules, "kicad_dru"),
    (FileKind::ZipArchive, "zip"),
    (FileKind::JobsetFile, "kicad_jobset"),
];

const ALLOWED: &[&str] = &[
    r"^.*\.pro$",
    r"^.*\.kicad_pro$",
    r"^.*\.pdf$",
    r"^.*\.sch$",
    r"^.*\.kicad_sch$",
    r"^[^$].*\.brd$",
    r"^[^$].*\.kicad_pcb$",
    r"^[^$].*\.kicad_dru$",
    r"^[^$].*\.kicad_wks$",
    r"^[^$].*\.kicad_mod$",
    r"^.*\.net$",
    r"^.*\.cir$",
    r"^.*\.lib$",
    r"^.*\.kicad_sym$",
    r"^.*\.txt$",
    r"^.*\.md$",
    r"^.*\.pho$",
    r"^.*\.gbr$",
    r"^.*\.gbrjob$",
    r"^.*\.gb[alops]$",
    r"^.*\.gt[alops]$",
    r"^.*\.g[0-9]{1,2}$",
    r"^.*\.gm[0-9]{1,2}$",
    r"^.*\.gko$",
    r"^.*\.odt$",
    r"^.*\.htm$",
    r"^.*\.html$",
    r"^.*\.rpt$",
    r"^.*\.csv$",
    r"^.*\.pos$",
    r"^.*\.cmp$",
    r"^.*\.drl$",
    r"^.*\.nc$",
    r"^.*\.xnc$",
    r"^.*\.svg$",
    r"^.*\.ps$",
    r"^.*\.zip$",
    r"^.*\.kicad_jobset",
    r"^no KiCad files found",
];

struct Patterns {
    allowed: RegexSet,
    kinds: RegexSet,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        allowed: RegexSet::new(ALLOWED.iter().map(|p| format!("(?i){p}"))).expect("tree filters compile"),
        kinds: RegexSet::new(KIND_EXTENSIONS.iter().map(|(_, e)| format!(r"(?i)^.*\.{e}$"))).expect("tree extensions compile"),
    })
}

pub fn file_kind(path: &Path) -> Option<FileKind> {
    let name = path.to_string_lossy();
    let p = patterns();
    if !p.allowed.is_match(&name) {
        return None;
    }
    Some(p.kinds.matches(&name).iter().next().map_or(FileKind::Unknown, |i| KIND_EXTENSIONS[i].0))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeItem {
    pub name: String,
    pub path: PathBuf,
    pub kind: FileKind,
    pub root_file: bool,
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn stem_of(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn projects_in(entries: &[PathBuf]) -> HashSet<String> {
    entries.iter().filter(|p| p.extension().is_some_and(|e| e == "pro" || e == "kicad_pro")).map(|p| stem_of(p)).collect()
}

pub fn list_dir(dir: &Path, project_file: &Path, show_all_schematics: bool) -> Vec<TreeItem> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut entries: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    entries.sort();
    let projects = projects_in(&entries);
    let project_name = stem_of(project_file);
    let project_lower = project_name.to_lowercase();
    let prefix = format!("{project_lower}-");
    let canonical_project = std::fs::canonicalize(project_file).ok();
    let mut items: Vec<TreeItem> = Vec::new();
    for path in entries {
        let is_project = canonical_project.is_some() && std::fs::canonicalize(&path).ok() == canonical_project;
        if is_project || is_hidden(&path) {
            continue;
        }
        let kind = if path.is_dir() {
            FileKind::Directory
        } else {
            match file_kind(&path) {
                Some(kind) => kind,
                None => continue,
            }
        };
        let name = stem_of(&path);
        if kind == FileKind::LegacyProject && name.eq_ignore_ascii_case(&project_name) {
            continue;
        }
        let ext = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        if !show_all_schematics && (ext == "sch" || ext == "kicad_sch") && !projects.contains(&name) {
            continue;
        }
        let lower = name.to_lowercase();
        let root_file = lower == project_lower || lower.starts_with(&prefix);
        items.push(TreeItem { name: name_of(&path), path, kind, root_file });
    }
    let mut projects = HashSet::new();
    let mut schematics = HashSet::new();
    for item in &items {
        match item.kind {
            FileKind::JsonProject => { projects.insert(stem_of(&item.path).to_ascii_lowercase()); }
            FileKind::SexprSchematic => { schematics.insert(stem_of(&item.path).to_ascii_lowercase()); }
            _ => {}
        }
    }
    items.retain(|item| match item.kind {
        FileKind::LegacyProject => !projects.contains(&stem_of(&item.path).to_ascii_lowercase()),
        FileKind::LegacySchematic => !schematics.contains(&stem_of(&item.path).to_ascii_lowercase()),
        _ => true,
    });
    items.sort_by_cached_key(|i| (i.kind != FileKind::Directory, !i.root_file, i.path.to_string_lossy().to_lowercase()));
    items
}

pub fn in_git_repository(project_file: &Path) -> bool {
    project_file.ancestors().skip(1).any(|dir| dir.join(".git").exists())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectTree {
    pub root: String,
    pub project_file: PathBuf,
    pub exists: bool,
    pub items: Vec<TreeItem>,
}

pub fn project_tree(project_file: &Path, show_all_schematics: bool) -> ProjectTree {
    let mut exists = project_file.is_file();
    if !exists {
        exists = project_file.with_extension("pro").is_file();
    }
    let dir = project_file.parent().unwrap_or(Path::new(""));
    let items = if exists { list_dir(dir, project_file, show_all_schematics) } else { Vec::new() };
    ProjectTree { root: name_of(project_file), project_file: project_file.to_path_buf(), exists, items }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_follow_kicad_order() {
        assert_eq!(file_kind(Path::new("x/a.kicad_pcb")), Some(FileKind::SexprPcb));
        assert_eq!(file_kind(Path::new("x/a-F_Cu.gbr")), Some(FileKind::Gerber));
        assert_eq!(file_kind(Path::new("x/a.GTL")), Some(FileKind::Gerber));
        assert_eq!(file_kind(Path::new("x/a.gbrjob")), Some(FileKind::GerberJobFile));
        assert_eq!(file_kind(Path::new("x/a.ps")), Some(FileKind::Unknown));
        assert_eq!(file_kind(Path::new("x/a.png")), None);
        assert_eq!(file_kind(Path::new("x/a.kicad_jobset")), Some(FileKind::JobsetFile));
    }
}
