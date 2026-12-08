//! Provides the layer of each served skill, atom, molecule or organism, and the skills it links to, to support
//! `list`, `describe` and `add` alike so that each of them sorts and gathers skills by the same rule.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::index::{Index, SkillEntry};

/// How a skill is built from other skills, by the links of its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Layer {
    /// Links to no skill.
    Atom,
    /// Links only to atoms.
    Molecule,
    /// Links to at least one skill that is not an atom.
    Organism,
}

impl Layer {
    pub(crate) const ALL: [Layer; 3] = [Layer::Atom, Layer::Molecule, Layer::Organism];

    /// The name that `list` prints and `describe` answers.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Layer::Atom => "atom",
            Layer::Molecule => "molecule",
            Layer::Organism => "organism",
        }
    }
}

/// The links and the layer of each served skill, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Layers {
    links: BTreeMap<String, Vec<String>>,
}

impl Layers {
    /// Reads the links of each skill that no earlier library hides. A link is a name of
    /// `requires`, or the `skill` of an `open_when` item, that names another served skill.
    #[must_use]
    pub(crate) fn of(index: &Index) -> Layers {
        let served: Vec<&SkillEntry> = index
            .skills
            .iter()
            .filter(|entry| entry.shadowed_by.is_none())
            .collect();
        let names: BTreeSet<&str> = served.iter().map(|entry| entry.name.as_str()).collect();
        let links = served
            .iter()
            .map(|entry| {
                let linked: BTreeSet<&str> = declared_links(entry)
                    .filter(|name| *name != entry.name && names.contains(name))
                    .collect();
                let linked = linked.into_iter().map(str::to_owned).collect();
                (entry.name.clone(), linked)
            })
            .collect();
        Layers { links }
    }

    /// The served skills that `name` links to, sorted, each once.
    pub(crate) fn links(&self, name: &str) -> &[String] {
        self.links.get(name).map_or(&[], Vec::as_slice)
    }

    /// The layer of `name`. A name that no library serves has no links, and is an atom.
    pub(crate) fn layer(&self, name: &str) -> Layer {
        let links = self.links(name);
        if links.is_empty() {
            Layer::Atom
        } else if links.iter().all(|link| self.links(link).is_empty()) {
            Layer::Molecule
        } else {
            Layer::Organism
        }
    }

    /// `names` in their order, each once, then each skill that they link to, directly or
    /// through other skills, in the order they are reached.
    pub(crate) fn with_links(&self, names: &[String]) -> Vec<String> {
        let mut gathered: Vec<String> = Vec::new();
        for name in names {
            if !gathered.contains(name) {
                gathered.push(name.clone());
            }
        }
        let mut next = 0;
        while let Some(name) = gathered.get(next) {
            let new: Vec<String> = self
                .links(name)
                .iter()
                .filter(|link| !gathered.contains(link))
                .cloned()
                .collect();
            gathered.extend(new);
            next += 1;
        }
        gathered
    }
}

fn declared_links(entry: &SkillEntry) -> impl Iterator<Item = &str> {
    let metadata = entry.metadata.iter();
    let required = metadata
        .clone()
        .flat_map(|metadata| metadata.requires.iter().map(String::as_str));
    let opened = metadata.flat_map(|metadata| {
        metadata
            .open_when
            .iter()
            .filter_map(|item| item.skill.as_deref())
    });
    required.chain(opened)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::{Kind, OpenWhen, SkillMetadata};

    /// A served skill that requires `requires` and opens `opens`.
    fn skill(name: &str, requires: &[&str], opens: &[&str]) -> SkillEntry {
        let mut metadata = SkillMetadata::new(Kind::Rule, "testing");
        metadata.requires = requires.iter().map(|name| (*name).to_owned()).collect();
        metadata.open_when = opens
            .iter()
            .map(|name| OpenWhen {
                skill: Some((*name).to_owned()),
                file: None,
                when: "always".to_owned(),
            })
            .collect();
        let mut entry = SkillEntry::new(name, "main");
        entry.metadata = Some(metadata);
        entry
    }

    fn layers(skills: Vec<SkillEntry>) -> Layers {
        Layers::of(&Index { skills })
    }

    #[test]
    fn a_skill_with_no_links_is_an_atom() {
        let mut replacing = skill("new", &[], &[]);
        if let Some(metadata) = replacing.metadata.as_mut() {
            metadata.replaces = vec!["old".to_owned()];
        }
        let layers = layers(vec![
            replacing,
            skill("old", &[], &[]),
            skill("itself", &["itself"], &["itself"]),
            skill("lost", &["nowhere"], &[]),
            SkillEntry::new("bare", "main"),
        ]);

        for name in ["new", "old", "itself", "lost", "bare"] {
            assert_eq!(layers.layer(name), Layer::Atom, "{name}");
            assert!(layers.links(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn a_skill_that_links_only_to_atoms_is_a_molecule() {
        let layers = layers(vec![
            skill("atom", &[], &[]),
            skill("other-atom", &[], &[]),
            skill("molecule", &["other-atom", "atom"], &["atom"]),
        ]);

        assert_eq!(layers.layer("molecule"), Layer::Molecule);
        assert_eq!(layers.links("molecule"), ["atom", "other-atom"]);
    }

    #[test]
    fn a_skill_that_links_to_a_skill_with_links_is_an_organism_and_so_is_a_cycle() {
        let layers = layers(vec![
            skill("atom", &[], &[]),
            skill("molecule", &["atom"], &[]),
            skill("organism", &[], &["molecule", "atom"]),
            skill("ping", &[], &["pong"]),
            skill("pong", &["ping"], &[]),
        ]);

        for name in ["organism", "ping", "pong"] {
            assert_eq!(layers.layer(name), Layer::Organism, "{name}");
        }
    }

    #[test]
    fn a_link_goes_to_the_copy_that_no_earlier_library_hides() {
        let mut hidden = skill("atom", &["molecule"], &[]);
        hidden.shadowed_by = Some("first".to_owned());
        let layers = layers(vec![
            skill("atom", &[], &[]),
            skill("molecule", &["atom"], &[]),
            hidden,
        ]);

        assert_eq!(layers.layer("atom"), Layer::Atom);
        assert_eq!(layers.layer("molecule"), Layer::Molecule);
    }

    #[test]
    fn with_links_gathers_every_part_once_after_the_names_asked() {
        let layers = layers(vec![
            skill("atom", &[], &[]),
            skill("molecule", &["atom"], &[]),
            skill("organism", &["molecule"], &[]),
            skill("ping", &[], &["pong"]),
            skill("pong", &["ping", "atom"], &[]),
        ]);
        let names = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };

        assert_eq!(
            layers.with_links(&names(&["organism", "ping", "organism"])),
            names(&["organism", "ping", "molecule", "pong", "atom"])
        );
        assert_eq!(layers.with_links(&names(&["atom"])), names(&["atom"]));
    }
}
