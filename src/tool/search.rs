//! The tool `search`: one answer for each request form, read from one scan of the served
//! libraries on each call.

use serde_json::Value;

use super::ToolError;
use crate::engine::library::Libraries;
use crate::engine::search::{self, Index, IndexVersion, SearchError, SearchRequest};
use crate::engine::vocabulary::embedded_version;

/// The index and its version come from one scan of the disk on each call, as
/// `head` scans on each call.
pub(super) fn search(libraries: &Libraries, arguments: &Value) -> Result<Value, ToolError> {
    let answer = || -> Result<Value, SearchError> {
        let request: SearchRequest =
            serde_json::from_value(arguments.clone()).map_err(|error| {
                SearchError::BadArguments {
                    message: error.to_string(),
                }
            })?;
        let index = Index::load(libraries)?;
        let version = IndexVersion::of(&index, Some(&embedded_version()));
        let response = search::search(&index, &version, &request)?;
        Ok(serde_json::to_value(&response).expect("an answer of strings and numbers is JSON"))
    };
    answer().map_err(|error| ToolError::new(error.code(), error.to_string()))
}
