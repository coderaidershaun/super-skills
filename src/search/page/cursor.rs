//! An offset continues the same request on the same library and engine in the same result order.

use serde::Serialize;

use crate::library::sha256_hex;
use crate::search::index::IndexVersion;
use crate::search::request::{RequestForm, SearchRequest};
use crate::search::response::SearchError;

const CURSOR_TAG: &str = "c1";
const BINDING_DIGITS: usize = 16;

/// What binds a cursor to one request on one version of the library.
#[derive(Debug)]
pub(crate) struct CursorKey {
    version: String,
    request: String,
}

/// The part of a request that the cursor binds, in this field order. The
/// `facts` of the form are sorted by name, so their order as sent does not count.
#[derive(Serialize)]
struct Bound<'a> {
    engine: String,
    order: Vec<&'a str>,
    form: RequestForm,
    kinds: &'a Option<Vec<String>>,
    categories: &'a Option<Vec<String>>,
}

impl CursorKey {
    pub(crate) fn new(
        version: &IndexVersion,
        request: &SearchRequest,
        form: &RequestForm,
        order: Vec<&str>,
    ) -> Self {
        let mut form = form.clone();
        form.facts.sort_keys();
        let bound = Bound {
            engine: crate::search::engine(),
            order,
            form,
            kinds: &request.kinds,
            categories: &request.categories,
        };
        let text = serde_json::to_string(&bound).expect("a request form is JSON");
        let digest = sha256_hex(text.as_bytes());
        let version = version.0.strip_prefix("sha256:").unwrap_or(&version.0);
        CursorKey {
            version: version.chars().take(BINDING_DIGITS).collect(),
            request: digest[..BINDING_DIGITS].to_owned(),
        }
    }

    /// The cursor of the page that starts at `offset`.
    pub(super) fn cursor(&self, offset: usize) -> String {
        format!("{CURSOR_TAG}.{offset}.{}.{}", self.version, self.request)
    }

    /// The offset that `cursor` continues from. The caller checks it against
    /// the length of the list.
    pub(crate) fn read(&self, cursor: &str) -> Result<usize, SearchError> {
        let bad = |reason: &str| SearchError::BadCursor {
            reason: reason.to_owned(),
        };
        let parts: Vec<&str> = cursor.split('.').collect();
        let [tag, offset, version, request] = parts[..] else {
            return Err(bad("it is not four parts joined by `.`"));
        };
        if tag != CURSOR_TAG {
            return Err(bad("its tag is not `c1`"));
        }
        if offset.is_empty() || !offset.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(bad("its offset is not a decimal number"));
        }
        let offset: usize = offset.parse().map_err(|_| bad("its offset is too large"))?;
        if !is_binding(version) || !is_binding(request) {
            return Err(bad("its bindings are not 16 lower-case hex digits"));
        }
        if version != self.version {
            return Err(SearchError::StaleCursor);
        }
        if request != self.request {
            return Err(bad("the request, search engine or result order changed"));
        }
        Ok(offset)
    }
}

fn is_binding(text: &str) -> bool {
    text.len() == BINDING_DIGITS
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
