//! Provides the index of the served skills, three lookups over it in order of trust and the layer of each skill,
//! to support the tools and commands that read a skill library so that a search by code gives one answer.

mod answer;
mod claims;
mod files;
mod index;
mod keyword;
mod layer;
mod load;
mod page;
mod request;
mod response;

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod claims_tests;
#[cfg(test)]
mod keyword_tests;

pub(crate) use answer::search;
pub(crate) use index::{
    Claims, FileEntry, FileRole, Index, IndexVersion, Kind, OpenWhen, Placement, Scope, SkillEntry,
};
pub(crate) use keyword::KeywordTable;
pub(crate) use layer::{Layer, Layers};
pub(crate) use load::SkillSource;
#[cfg(test)]
pub(crate) use request::MAX_NEED_WORDS;
pub(crate) use request::SearchRequest;
pub(crate) use response::SearchError;
