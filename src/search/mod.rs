//! Search of a skill library by code: three lookups in order of trust over an index of the served
//! skills, and the one answer that the `search` tool gives.

mod answer;
mod claims;
mod files;
mod index;
mod keyword;
mod load;
mod page;
mod request;
mod response;

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod claims_tests;

pub(crate) use answer::search;
pub(crate) use index::{
    Claims, FileEntry, FileRole, Index, IndexVersion, Kind, OpenWhen, Placement, Scope, SkillEntry,
};
pub(crate) use keyword::KeywordTable;
pub(crate) use load::SkillSource;
pub(crate) use request::SearchRequest;
pub(crate) use response::SearchError;
