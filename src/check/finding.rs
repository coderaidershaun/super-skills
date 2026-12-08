//! Provides the name and permanent ID of each rule of a skill, in the order findings are given in, and the finding of one
//! broken rule in one file, to support the check of skills so that each report names its rules alike.

use std::path::PathBuf;

/// One rule of a skill. The order is the order findings are given in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Rule {
    /// The header opens on line 1 with `---` and is closed by `---`. A harness
    /// reads a header only when `---` is the first line.
    H1,
    /// The header is valid YAML and a mapping. A harness may load a skill with a
    /// broken header with no fields set, and say nothing.
    H2,
    /// `name` is the folder name, in lowercase words joined by hyphens, because
    /// a library finds a skill by its folder.
    H3,
    /// `description` is not empty and holds no "use when" phrase. A reader is
    /// shown both keys, so that text would be given twice.
    H4,
    /// `when_to_use` is not empty and starts with `Use when`. The builder
    /// chooses skills by this line.
    H5,
    /// A plain `description` or `when_to_use` is not cut short by YAML.
    H6,
    /// Every header key is one of `KNOWN_KEYS`.
    H8,
    /// `description` and `when_to_use` together have at most 60 words. A
    /// caller reads both for every skill it chooses among, so each extra word
    /// costs context in every task.
    H9,
    /// `SKILL.md` has text after the header.
    B1,
    /// `SKILL.md` has at most 500 lines. A loaded skill stays in context, so
    /// long material belongs in files that the skill links to.
    B2,
    /// Each link to a Markdown file points to a file of the same skill. A
    /// reader may be given one skill's folder alone, so a link out of it names
    /// a file the reader may not have.
    B3,
    /// Each code span `<skill>/<file>.md` whose `<skill>` is a skill beside the
    /// checked one or of the embedded library names a Markdown file of that
    /// skill: its `SKILL.md`, or a file in its folder or below it. An agent
    /// told to read a file that is not there goes on without it.
    B4,
    /// The text after the header of `SKILL.md` has at most 1,500 words. An
    /// agent reads all of `SKILL.md`, so the text for one step or one case
    /// belongs in a sibling file that the agent reads only when it needs it.
    B5,
    /// Each other skill that a code span of the skill's files names, alone as
    /// `<skill>` or as a path `<skill>/<file>`, is a skill that the header
    /// links to in `requires` or `open_when`. A name in the text that the
    /// header does not declare is a link that no search, layer or check sees.
    B6,
    /// `metadata.kind` is one of the kinds of the vocabulary. The rules M1 to
    /// M13 run only on a `metadata` map that holds a key a search reads, such
    /// as `kind`; a skill without one is found by its name and text alone.
    M1,
    /// `metadata.category` is one of the categories of the vocabulary.
    M2,
    /// `metadata.claims` holds only the fields `facts`, `activity`, `touches`,
    /// `quality` and `artefact`, and each claim is a term of the vocabulary
    /// that a skill may claim, with a value of the fact's type. A misspelt
    /// term matches no search, and nothing reports it.
    M3,
    /// `metadata.placement` is `full` or `open-when`.
    M4,
    /// Each key of `metadata.scope` is a scope key of the vocabulary, and
    /// holds a list of at least one allowed value.
    M5,
    /// `metadata.not_when` is one line, and is there when the scope has a key,
    /// because a caller sees it when the scope leaves the skill out.
    M6,
    /// `metadata.intents` holds three to five pieces of text, none empty.
    M7,
    /// Each item of `metadata.files` has a `path` other than `SKILL.md`, a
    /// `role` of `topic`, `language` or `code`, and a vocabulary `language`
    /// when its role is `language` or `code`. Its own `intents`, when there,
    /// are one to five pieces of text.
    M8,
    /// `metadata.files` lists every file of the skill folder but `SKILL.md`,
    /// and every file it lists is in the folder.
    M9,
    /// Each item of `metadata.open_when` has its case in `when`, and names a
    /// skill, a file of this skill, or a file of another skill that exists.
    M10,
    /// Each skill that `metadata.requires` or `metadata.replaces` names
    /// exists.
    M11,
    /// `metadata.max_topics` is a positive whole number.
    M12,
    /// The fields of `metadata` that a search reads hold at most 120 words,
    /// not counting keys or file paths.
    M13,
    /// Each phrase of `metadata.intents` finds its own skill in the top five
    /// of a keyword search among the checked skills and the embedded library,
    /// where a checked skill hides the embedded skill of its name.
    M14,
    /// The header links to at most 3 skills, and each skill it links to is an
    /// atom, which links to no skill. So every skill is an atom or a molecule
    /// of atoms, and a reader of a molecule reads at most one hop more.
    M15,
}

impl Rule {
    /// The permanent rule ID, such as `H1`.
    #[must_use]
    pub(super) fn id(self) -> &'static str {
        match self {
            Rule::H1 => "H1",
            Rule::H2 => "H2",
            Rule::H3 => "H3",
            Rule::H4 => "H4",
            Rule::H5 => "H5",
            Rule::H6 => "H6",
            Rule::H8 => "H8",
            Rule::H9 => "H9",
            Rule::B1 => "B1",
            Rule::B2 => "B2",
            Rule::B3 => "B3",
            Rule::B4 => "B4",
            Rule::B5 => "B5",
            Rule::B6 => "B6",
            Rule::M1 => "M1",
            Rule::M2 => "M2",
            Rule::M3 => "M3",
            Rule::M4 => "M4",
            Rule::M5 => "M5",
            Rule::M6 => "M6",
            Rule::M7 => "M7",
            Rule::M8 => "M8",
            Rule::M9 => "M9",
            Rule::M10 => "M10",
            Rule::M11 => "M11",
            Rule::M12 => "M12",
            Rule::M13 => "M13",
            Rule::M14 => "M14",
            Rule::M15 => "M15",
        }
    }
}

/// One broken rule in one file of a skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Finding {
    /// The file the finding is in, relative to the skill folder.
    pub(super) file: PathBuf,
    pub(super) rule: Rule,
    /// What is wrong, in words for a person.
    pub(super) message: String,
}
