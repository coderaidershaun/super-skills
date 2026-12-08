//! Provides the check of skills: reads each skill and the links of every skill beside it from disk, runs the rules, and
//! gives the report, to support `check` so that a bad path stops the command before any output.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::SkillsError;
use super::intents;
use super::references::KnownSkills;
use super::rules::{Skill, SkillFile, check_skill};
use crate::library::{Header, SKILL_FILE, embedded_paths, embedded_skill_texts};

/// One skill read from disk, with the paths to print it by.
#[derive(Debug)]
struct LoadedSkill {
    /// The path as the user wrote it.
    written: PathBuf,
    /// The skill folder as the user wrote it. A finding's path is this joined
    /// with the file's path inside the skill.
    written_folder: PathBuf,
    skill: Skill,
    /// Each file of each skill in the folder that holds the skill, as
    /// `<skill>/<file>`.
    neighbours: BTreeSet<PathBuf>,
    /// The skills that the header of each skill in that folder links to.
    neighbour_links: BTreeMap<String, BTreeSet<String>>,
}

impl LoadedSkill {
    fn load(written: &Path) -> Result<LoadedSkill, SkillsError> {
        let (skill_file, written_folder) = skill_file_of(written)?;
        let folder = absolute_skill_folder(&skill_file).map_err(SkillsError::read(written))?;
        let mut files = Vec::new();
        let mut other_files = Vec::new();
        for file in files_below(&folder)? {
            if is_markdown(&file) {
                let text = read_text(&folder.join(&file))?;
                files.push(SkillFile { path: file, text });
            } else {
                other_files.push(file);
            }
        }
        // The skills beside it are known wherever it is, so a skill checked
        // alone, in the folder of its library, knows them.
        let skills_folder = folder.parent().unwrap_or(&folder);
        let neighbours = skill_paths(skills_folder)?;
        let neighbour_links = skill_links(skills_folder)?;

        Ok(LoadedSkill {
            written: written.to_path_buf(),
            written_folder,
            skill: Skill {
                folder: file_name(&folder),
                files,
                other_files,
            },
            neighbours,
            neighbour_links,
        })
    }
}

/// The skills that a `SKILL.md` text links to in its header; none when it has no header.
fn links_of_text(text: &str) -> BTreeSet<String> {
    Header::of_skill_file(text)
        .and_then(|header| header.metadata().map(|metadata| metadata.linked_skills()))
        .unwrap_or_default()
}

/// The links of each skill in `skills_folder`, by name.
fn skill_links(skills_folder: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, SkillsError> {
    let mut links = BTreeMap::new();
    for folder in skill_folders(skills_folder)? {
        let text = read_text(&folder.join(SKILL_FILE))?;
        links.insert(file_name(&folder), links_of_text(&text));
    }
    Ok(links)
}

/// The skills that `written` names: itself, or, for a folder with no
/// `SKILL.md` whose folders hold skills, each of those, in name order.
fn skills_of(written: &Path) -> Result<Vec<PathBuf>, SkillsError> {
    if !written.is_dir() || written.join(SKILL_FILE).is_file() {
        return Ok(vec![written.to_path_buf()]);
    }
    let mut names: Vec<_> = skill_folders(written)?
        .iter()
        .map(|folder| file_name(folder))
        .collect();
    if names.is_empty() {
        return Ok(vec![written.to_path_buf()]);
    }
    names.sort();
    Ok(names.into_iter().map(|name| written.join(name)).collect())
}

/// The `SKILL.md` that `written` names, and the skill folder as the user
/// wrote it.
fn skill_file_of(written: &Path) -> Result<(PathBuf, PathBuf), SkillsError> {
    let metadata = match fs::metadata(written) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(SkillsError::Missing {
                path: written.to_path_buf(),
            });
        }
        Err(source) => {
            return Err(SkillsError::Read {
                path: written.to_path_buf(),
                source,
            });
        }
    };

    if metadata.is_dir() {
        let skill_file = written.join(SKILL_FILE);
        if !skill_file.is_file() {
            return Err(SkillsError::NoSkillFile {
                path: written.to_path_buf(),
            });
        }
        return Ok((skill_file, written.to_path_buf()));
    }
    if written.file_name() == Some(OsStr::new(SKILL_FILE)) {
        let folder = written.parent().unwrap_or(Path::new(""));
        return Ok((written.to_path_buf(), folder.to_path_buf()));
    }
    Err(SkillsError::NotSkillFile {
        path: written.to_path_buf(),
    })
}

/// The absolute path of the folder that holds `skill_file`. A skill folder
/// that is a link keeps its own name and its place, because a harness names
/// a skill by its entry in the skills folder.
fn absolute_skill_folder(skill_file: &Path) -> io::Result<PathBuf> {
    let folder = skill_file.parent().unwrap_or(Path::new("."));
    match (folder.parent(), folder.file_name()) {
        (Some(parent), Some(name)) if !parent.as_os_str().is_empty() => {
            Ok(parent.canonicalize()?.join(name))
        }
        // Known limitation: a path such as `.` names the working folder, which
        // is always the real folder, so a linked skill checked from inside
        // itself is named by the folder that the link points to.
        _ => folder.canonicalize(),
    }
}

fn is_markdown(file: &Path) -> bool {
    file.extension() == Some(OsStr::new("md"))
}

/// Every file at or below `root`, relative to it: `SKILL.md` first, then the
/// others in path order.
fn files_below(root: &Path) -> Result<Vec<PathBuf>, SkillsError> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).map_err(SkillsError::read(&folder))? {
            let entry = entry.map_err(SkillsError::read(&folder))?;
            let path = entry.path();
            let file_type = entry.file_type().map_err(SkillsError::read(&path))?;
            // A link to a folder is followed only at the top, where a skills
            // folder may link to a skill. Deeper links are not followed, so a
            // loop of links cannot make the walk run forever.
            let is_linked_folder = folder == root && file_type.is_symlink() && path.is_dir();
            if file_type.is_dir() || is_linked_folder {
                folders.push(path);
            } else if path.is_file() {
                let relative = path.strip_prefix(root).unwrap_or(&path);
                files.push(relative.to_path_buf());
            }
        }
    }
    files.sort_by_key(|file| (file != Path::new(SKILL_FILE), file.clone()));
    Ok(files)
}

fn read_text(path: &Path) -> Result<String, SkillsError> {
    let bytes = fs::read(path).map_err(SkillsError::read(path))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Each file of each skill in `skills_folder`, relative to it, such as
/// `test-tdd/SKILL.md`.
fn skill_paths(skills_folder: &Path) -> Result<BTreeSet<PathBuf>, SkillsError> {
    let mut paths = BTreeSet::new();
    for folder in skill_folders(skills_folder)? {
        let name = file_name(&folder);
        for file in files_below(&folder)? {
            paths.insert(Path::new(&name).join(file));
        }
    }
    Ok(paths)
}

/// Each skill folder directly in `place`, or none when `place` does not exist.
fn skill_folders(place: &Path) -> Result<Vec<PathBuf>, SkillsError> {
    let entries = match fs::read_dir(place) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(SkillsError::Read {
                path: place.to_path_buf(),
                source,
            });
        }
    };
    let mut folders = Vec::new();
    for entry in entries {
        let folder = entry.map_err(SkillsError::read(place))?.path();
        if folder.is_dir() && folder.join(SKILL_FILE).is_file() {
            folders.push(folder);
        }
    }
    Ok(folders)
}

/// What a check of skills found: the lines for stdout, and the counts that the closing error
/// line gives when a rule is broken.
pub(super) struct Report {
    /// One `ok <path>` line for each skill that passes, and one line for each finding, in the
    /// order of the skills.
    pub(super) lines: Vec<String>,
    findings: usize,
    skills_with_findings: usize,
    skills: usize,
}

impl Report {
    /// [`SkillsError::Findings`] with the counts when any rule is broken.
    pub(super) fn verdict(&self) -> Result<(), SkillsError> {
        if self.findings == 0 {
            return Ok(());
        }
        Err(SkillsError::Findings {
            findings: self.findings,
            skills_with_findings: self.skills_with_findings,
            skills: self.skills,
        })
    }
}

/// Checks each skill that `written` names: the skill itself, or each skill folder in it. Each
/// intent phrase of each skill must also find that skill among the checked skills and the skills
/// of the embedded library.
///
/// # Errors
/// - [`SkillsError::Missing`], [`SkillsError::NoSkillFile`],
///   [`SkillsError::NotSkillFile`] or [`SkillsError::Read`] for the first
///   path that is not a readable skill.
/// - [`SkillsError::Search`] if the keyword search of the intent check fails.
pub(super) fn check(written: &Path) -> Result<Report, SkillsError> {
    let mut skills = Vec::new();
    for skill in skills_of(written)? {
        skills.push(LoadedSkill::load(&skill)?);
    }
    let mut known = KnownSkills::default();
    for file in embedded_paths() {
        known.insert(file);
    }
    for (name, text) in embedded_skill_texts() {
        known.set_links(&name, links_of_text(&text));
    }
    for loaded in &skills {
        for file in &loaded.neighbours {
            known.insert(file.clone());
        }
        for (name, links) in &loaded.neighbour_links {
            known.set_links(name, links.clone());
        }
    }
    let checked: Vec<&Skill> = skills.iter().map(|loaded| &loaded.skill).collect();
    let intent_found = intents::findings(&checked)?;

    let mut lines = Vec::new();
    let mut findings = 0;
    let mut skills_with_findings = 0;
    for (loaded, intent_found) in skills.iter().zip(intent_found) {
        let mut found = check_skill(&loaded.skill, &known);
        found.extend(intent_found);
        if found.is_empty() {
            lines.push(format!("ok {}", loaded.written.display()));
            continue;
        }
        findings += found.len();
        skills_with_findings += 1;
        for finding in found {
            let file = loaded.written_folder.join(&finding.file);
            lines.push(format!(
                "{}: {}: {}",
                file.display(),
                finding.rule.id(),
                finding.message
            ));
        }
    }
    Ok(Report {
        lines,
        findings,
        skills_with_findings,
        skills: skills.len(),
    })
}
