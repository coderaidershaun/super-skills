//! The shared vocabulary of skill headers, embedded in the binary and read
//! once: what the check of skills holds a header to and what a search request reads.

mod file;
mod header;
mod request;

pub use file::{Alias, BroaderTerm, Relation, TermGroup, ValueAlias};
pub(in crate::engine) use file::{Fact, FactType, Group};

use std::sync::LazyLock;

use serde_json::{Map, Value};

use file::{AliasesFile, ScopeKey, TermsFile};
use header::ID_PATTERN;

/// The `terms.json` the binary embeds, as text, for a reader that needs the
/// file's own JSON rather than its terms.
const TERMS_JSON: &str = include_str!("../../../vocab/terms.json");
const ALIASES_JSON: &str = include_str!("../../../vocab/aliases.json");

static VOCABULARY: LazyLock<Vocabulary> = LazyLock::new(|| {
    let terms: TermsFile = serde_json::from_str(TERMS_JSON)
        .expect("the embedded vocab/terms.json must have the form its contract gives");
    let aliases: AliasesFile = serde_json::from_str(ALIASES_JSON)
        .expect("the embedded vocab/aliases.json must have the form its contract gives");
    for fact in &terms.facts.terms {
        if let Some(pattern) = &fact.pattern {
            assert_eq!(
                pattern, ID_PATTERN,
                "the check of skills cannot check the pattern of the fact `{}`",
                fact.term
            );
        }
    }
    assert_eq!(
        aliases.vocabulary, terms.version,
        "the embedded alias table must be written for the embedded terms version"
    );
    Vocabulary {
        terms_version: terms.version,
        aliases_version: aliases.version,
        kinds: terms.kinds,
        categories: terms.categories,
        activities: terms.activities,
        touches: terms.touches,
        qualities: terms.qualities,
        artefacts: terms.artefacts,
        facts: terms.facts.terms,
        scope_keys: terms.scope_keys.terms,
        aliases: aliases.aliases,
        broader_terms: aliases.broader_terms,
        value_aliases: aliases.value_aliases,
    }
});

/// The terms of `vocab/terms.json` and the table of
/// `vocab/aliases.json`.
#[derive(Debug)]
pub struct Vocabulary {
    terms_version: String,
    aliases_version: String,
    kinds: Group,
    categories: Group,
    activities: Group,
    touches: Group,
    qualities: Group,
    artefacts: Group,
    facts: Vec<Fact>,
    scope_keys: Vec<ScopeKey>,
    aliases: Vec<Alias>,
    broader_terms: Vec<BroaderTerm>,
    value_aliases: Vec<ValueAlias>,
}

impl Vocabulary {
    #[must_use]
    pub fn embedded() -> &'static Vocabulary {
        &VOCABULARY
    }

    /// The group of terms that `group` names.
    fn group(&self, group: TermGroup) -> &Group {
        match group {
            TermGroup::Kinds => &self.kinds,
            TermGroup::Categories => &self.categories,
            TermGroup::Activities => &self.activities,
            TermGroup::Touches => &self.touches,
            TermGroup::Qualities => &self.qualities,
            TermGroup::Artefacts => &self.artefacts,
        }
    }
}

/// The top-level `version` of the embedded `terms.json`: the one vocabulary
/// that every served library is read with, whatever lies beside its folder.
pub(crate) fn embedded_version() -> String {
    Vocabulary::embedded().terms_version().to_owned()
}

/// Each group of terms of the embedded `terms.json`, keyed by its name as the
/// file holds it: every top-level entry whose value is an object.
pub(crate) fn embedded_term_groups() -> Map<String, Value> {
    let Value::Object(top) =
        serde_json::from_str(TERMS_JSON).expect("the embedded vocab/terms.json must be JSON")
    else {
        unreachable!("the embedded vocab/terms.json is an object, as its contract gives");
    };
    top.into_iter()
        .filter(|(_, group)| group.is_object())
        .collect()
}
