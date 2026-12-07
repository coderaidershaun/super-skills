//! Search of a skill library by code: three lookups in order of trust over an index of the served
//! skills, and the one answer that the `search` tool gives.

mod answer;
mod claims;
mod files;
mod index;
mod index_file;
mod keyword;
mod load;
mod page;
mod request;
mod response;

// A `pub use` name is lent to the tests of this package and is no promise of the crate (see
// `src/lib.rs`); `tests/fitness/public_surface.rs` holds the list. A name that only the crate reads
// is `pub(crate)`.
pub use answer::search;
pub use claims::{language_gaps, lookup_a, lookup_b, required_skills};
pub use files::choose_files;
pub(crate) use index::{Claims, Scope};
pub use index::{
    FileEntry, FileRole, Index, IndexVersion, Kind, OpenWhen, Placement, SkillEntry, SkillMetadata,
};
pub use index_file::IndexFile;
pub use keyword::{KeywordTable, lookup_c};
pub use load::CARD_WORDS;
pub(crate) use load::SkillSource;
pub use page::estimated_tokens;
pub use request::{
    AskedTerm, Evidence, FormTerms, Need, RequestForm, SearchRequest, TermField, TextQuery,
};
pub use response::{Candidate, FileChoice, Found, Gap, Question, SearchError, Tier};
