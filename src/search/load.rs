//! Builds the index from the served library folders: one entry for each
//! skill and one for each of its files, read from the skill's header.

use std::path::PathBuf;

use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::index::{
    Claims, FileEntry, FileRole, Index, Kind, OpenWhen, Placement, Scope, SkillEntry, SkillMetadata,
};
use super::request::Facts;
use super::response::SearchError;
use crate::library::{
    Header, Libraries, Library, Metadata, Parts, ReadError, SKILL_FILE, one_line,
};

/// The most words of the one line a card shows.
const CARD_WORDS: usize = 30;

/// One skill folder to read into an index entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SkillSource {
    pub(crate) name: String,
    pub(crate) library: String,
    pub(crate) library_priority: usize,
    /// The library of the earlier copy of the same name, when one hides it.
    pub(crate) shadowed_by: Option<String>,
    /// The whole text of `SKILL.md`.
    pub(crate) skill_md: String,
    /// Every served file of the folder, `SKILL.md` too, as `(path, sha256)`.
    pub(crate) files: Vec<(String, String)>,
}

impl Index {
    /// The index of the skills in `folders`, in priority order, with no
    /// embedded library: the loader that a test runs over a fixture folder.
    #[cfg(test)]
    pub(super) fn from_folders(folders: &[PathBuf]) -> Result<Index, SearchError> {
        let libraries = Libraries::open(folders, crate::library::Embedded::Left)?;
        Index::load(&libraries)
    }

    pub(crate) fn load(libraries: &Libraries) -> Result<Index, SearchError> {
        // SMELL: `skill_places` does not say which library folder it could
        // not list, so the error names the first one. It needs to carry the
        // folder in its error.
        let places = libraries
            .skill_places()
            .map_err(|source| SearchError::ReadFolder {
                path: folder_of(libraries.library(0), ""),
                source,
            })?;
        let mut skills = Vec::with_capacity(places.len());
        for place in places {
            let library = libraries.library(place.library);
            let skill_md = library
                .read(&place.skill, SKILL_FILE)
                .map_err(|error| unreadable(&place.skill, error))?;
            let files = library
                .files(&place.skill)
                .map_err(|source| SearchError::ReadFolder {
                    path: folder_of(library, &place.skill),
                    source,
                })?;
            skills.push(SkillEntry::read(SkillSource {
                name: place.skill,
                library: library.name(),
                library_priority: place.library,
                shadowed_by: place
                    .shadowed_by
                    .map(|position| libraries.library(position).name()),
                skill_md: String::from_utf8_lossy(&skill_md).into_owned(),
                files,
            }));
        }
        Ok(Index { skills })
    }
}

fn folder_of(library: &Library, skill: &str) -> PathBuf {
    match library {
        Library::Folder { root } => library
            .skill_folder(skill)
            .unwrap_or_else(|| root.join(skill)),
        Library::Embedded => PathBuf::from(library.name()).join(skill),
    }
}

fn unreadable(skill: &str, error: ReadError) -> SearchError {
    let reason = match error {
        ReadError::NotFound => "the file is not there".to_owned(),
        ReadError::Unreadable(message) => {
            let prefix = format!("cannot read {skill}/{SKILL_FILE}: ");
            message
                .strip_prefix(&prefix)
                .map_or_else(|| message.clone(), str::to_owned)
        }
    };
    SearchError::UnreadableFile {
        skill: skill.to_owned(),
        file: SKILL_FILE.to_owned(),
        reason,
    }
}

impl SkillEntry {
    /// The entry of one skill. A header that cannot be read gives an entry
    /// with no `metadata`, never an error.
    #[must_use]
    pub(crate) fn read(source: SkillSource) -> SkillEntry {
        let header = Header::of_skill_file(&source.skill_md);
        let text = |key: &str| {
            header
                .as_ref()
                .and_then(|header| header.text(key))
                .unwrap_or_default()
        };
        let description = text("description");
        let when_to_use = text("when_to_use");
        let raw = header.as_ref().and_then(Header::metadata);
        let metadata = raw.as_ref().and_then(read_metadata);
        let listed = match (&metadata, &raw) {
            (Some(_), Some(raw)) => listed_files(raw),
            _ => Vec::new(),
        };
        let sha256 = source
            .files
            .iter()
            .find(|(path, _)| path == SKILL_FILE)
            .map(|(_, sha256)| sha256.clone())
            .unwrap_or_default();
        let mut files: Vec<FileEntry> = source
            .files
            .into_iter()
            .filter(|(path, _)| path != SKILL_FILE)
            .map(|(path, sha256)| file_entry(path, sha256, &listed))
            .collect();
        files.sort_by(|left, right| left.path.cmp(&right.path));
        SkillEntry {
            name: source.name,
            library: source.library,
            library_priority: source.library_priority,
            shadowed_by: source.shadowed_by,
            card: card_of(&description),
            description,
            when_to_use,
            sha256,
            words: body_words(&source.skill_md),
            metadata,
            files,
        }
    }
}

fn card_of(description: &str) -> String {
    let words: Vec<&str> = description.split_whitespace().take(CARD_WORDS).collect();
    words.join(" ")
}

fn body_words(skill_md: &str) -> usize {
    match Parts::split(skill_md) {
        Some(parts) => parts.body.split_whitespace().count(),
        None => skill_md.split_whitespace().count(),
    }
}

fn file_entry(path: String, sha256: String, listed: &[FileEntry]) -> FileEntry {
    let item = listed.iter().find(|item| item.path == path);
    match item {
        Some(item) => FileEntry {
            sha256,
            ..item.clone()
        },
        None => FileEntry {
            path,
            sha256,
            ..FileEntry::default()
        },
    }
}

/// The search map of a header, or `None` when `kind`, `category`, `claims`
/// or `scope` breaks the form: a wrong claim must never select or exclude a
/// skill, so such a skill is found by keyword only.
fn read_metadata(raw: &Metadata) -> Option<SkillMetadata> {
    let kind = match raw.get("kind")?.as_str()? {
        "rule" => Kind::Rule,
        "method" => Kind::Method,
        "tool" => Kind::Tool,
        "reference" => Kind::Reference,
        _ => return None,
    };
    let category = raw.get("category")?.as_str()?;
    let mut metadata = SkillMetadata::new(kind, category);
    if let Some(claims) = raw.get("claims") {
        metadata.claims = read_claims(claims)?;
    }
    if let Some(scope) = raw.get("scope") {
        metadata.scope = read_scope(scope)?;
    }
    if raw.get("placement").and_then(Yaml::as_str) == Some("open-when") {
        metadata.placement = Placement::OpenWhen;
    }
    metadata.not_when = raw.get("not_when").and_then(Yaml::as_str).map(one_line);
    metadata.intents = optional_list(raw.get("intents"));
    metadata.open_when = raw
        .get("open_when")
        .and_then(Yaml::as_vec)
        .map(|items| items.iter().filter_map(open_when_item).collect())
        .unwrap_or_default();
    metadata.requires = optional_list(raw.get("requires"));
    metadata.replaces = optional_list(raw.get("replaces"));
    metadata.max_topics = raw
        .get("max_topics")
        .and_then(Yaml::as_i64)
        .and_then(|count| usize::try_from(count).ok())
        .filter(|count| *count > 0);
    Some(metadata)
}

fn read_claims(value: &Yaml) -> Option<Claims> {
    let mut claims = Claims::default();
    for (key, value) in value.as_hash()? {
        match key.as_str()? {
            "facts" => claims.facts = read_facts(value)?,
            "activity" => claims.activity = text_list(value)?,
            "touches" => claims.touches = text_list(value)?,
            "quality" => claims.quality = text_list(value)?,
            "artefact" => claims.artefact = text_list(value)?,
            _ => return None,
        }
    }
    Some(claims)
}

fn read_facts(value: &Yaml) -> Option<Facts> {
    let mut facts = Facts::default();
    for (key, value) in value.as_hash()? {
        match key.as_str()? {
            "writes_code" => facts.writes_code = Some(value.as_bool()?),
            "languages" => facts.languages = text_list(value)?,
            "role" => facts.role = Some(value.as_str()?.to_owned()),
            "repo_has" => facts.repo_has = text_list(value)?,
            "repo_dependencies" => facts.repo_dependencies = text_list(value)?,
            _ => return None,
        }
    }
    Some(facts)
}

fn read_scope(value: &Yaml) -> Option<Scope> {
    let mut scope = Scope::default();
    for (key, value) in value.as_hash()? {
        match key.as_str()? {
            "writes_code" => {
                scope.writes_code = value
                    .as_vec()?
                    .iter()
                    .map(Yaml::as_bool)
                    .collect::<Option<_>>()?;
            }
            "languages" => scope.languages = text_list(value)?,
            "latency_scale" => scope.latency_scale = text_list(value)?,
            _ => return None,
        }
    }
    Some(scope)
}

/// The strings of a YAML list, or `None` when it is not a list of strings.
fn text_list(value: &Yaml) -> Option<Vec<String>> {
    value
        .as_vec()?
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect()
}

/// A list field that is read on its own: a broken one is empty.
fn optional_list(value: Option<&Yaml>) -> Vec<String> {
    value.and_then(text_list).unwrap_or_default()
}

fn field<'a>(map: &'a Hash, key: &str) -> Option<&'a Yaml> {
    map.get(&Yaml::String(key.to_owned()))
}

/// An optional text field of an item: `Some(None)` when it is absent, and
/// `None` when it is not text, which breaks the item.
fn optional_text(map: &Hash, key: &str) -> Option<Option<String>> {
    match field(map, key) {
        None => Some(None),
        Some(value) => value.as_str().map(|text| Some(text.to_owned())),
    }
}

fn open_when_item(item: &Yaml) -> Option<OpenWhen> {
    let map = item.as_hash()?;
    let when = field(map, "when")?.as_str()?.to_owned();
    let skill = optional_text(map, "skill")?;
    let file = optional_text(map, "file")?;
    if skill.is_none() && file.is_none() {
        return None;
    }
    Some(OpenWhen { skill, file, when })
}

/// The `files` items of the map, each as a file entry with no hash yet. An
/// item with no `path` text is left out; its other fields are read one by one.
fn listed_files(raw: &Metadata) -> Vec<FileEntry> {
    let Some(items) = raw.get("files").and_then(Yaml::as_vec) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let map = item.as_hash()?;
            let text = |key: &str| field(map, key).and_then(Yaml::as_str).map(str::to_owned);
            let role = match field(map, "role").and_then(Yaml::as_str) {
                Some("topic") => Some(FileRole::Topic),
                Some("language") => Some(FileRole::Language),
                Some("code") => Some(FileRole::Code),
                _ => None,
            };
            Some(FileEntry {
                path: text("path")?,
                sha256: String::new(),
                role,
                language: text("language"),
                when: text("when"),
                intents: optional_list(field(map, "intents")),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search")
    }

    fn index_of(folder: &Path) -> Index {
        Index::from_folders(&[folder.to_path_buf()]).expect("the index loads")
    }

    fn skill<'a>(index: &'a Index, name: &str) -> &'a SkillEntry {
        index
            .skills
            .iter()
            .find(|skill| skill.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the index"))
    }

    fn names(index: &Index) -> Vec<&str> {
        index
            .skills
            .iter()
            .map(|skill| skill.name.as_str())
            .collect()
    }

    const FIXTURE_SKILLS: [&str; 15] = [
        "fx-coding-rules",
        "fx-debugging",
        "fx-design-sketch",
        "fx-diagrams",
        "fx-failure-policy",
        "fx-gap-ts",
        "fx-latency",
        "fx-old-diagrams",
        "fx-proptest",
        "fx-release-notes",
        "fx-test-doubles",
        "fx-test-first",
        "fx-ts-errors",
        "fx-unit-tests",
        "fx-validation-plan",
    ];

    #[test]
    fn index_has_an_entry_for_each_skill_and_each_file() {
        let library = fixture();

        let index = index_of(&library);

        assert_eq!(names(&index), FIXTURE_SKILLS);
        let file_count = |name: &str| skill(&index, name).files.len();
        assert_eq!(file_count("fx-latency"), 5);
        assert_eq!(file_count("fx-coding-rules"), 2);
        assert_eq!(file_count("fx-release-notes"), 0);
        assert!(skill(&index, "fx-release-notes").metadata.is_none());
        let mut libraries = index.skills.iter().map(|skill| skill.library.as_str());
        assert!(libraries.all(|library| library == "skills-search"));
    }

    #[test]
    fn malformed_header_gives_an_entry_with_no_metadata() {
        let temp = tempfile::tempdir().expect("temp folder");
        let copy = temp.path().join("skills-search");
        copy_tree(&fixture(), &copy);
        fs::create_dir(copy.join("fx-broken")).expect("make skill folder");
        fs::write(
            copy.join("fx-broken/SKILL.md"),
            "---\nname: fx-broken\ndescription: A header with a tab.\nmetadata:\n\tkind: rule\n---\nBody.\n",
        )
        .expect("write SKILL.md");

        let index = index_of(&copy);

        let mut expected_names = FIXTURE_SKILLS.to_vec();
        expected_names.insert(0, "fx-broken");
        assert_eq!(names(&index), expected_names);
        assert!(skill(&index, "fx-broken").metadata.is_none());
        let original = index_of(&fixture());
        for name in FIXTURE_SKILLS {
            assert_eq!(skill(&index, name), skill(&original, name), "{name}");
        }
    }

    /// A copy of the folder `from` at `to`, with every file and folder below it.
    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).expect("make folder");
        for entry in fs::read_dir(from).expect("read folder") {
            let entry = entry.expect("entry");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("file type").is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).expect("copy file");
            }
        }
    }
}
