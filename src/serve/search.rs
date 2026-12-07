//! The tool `search`: one answer for each request form, read from one scan of the served
//! libraries on each call.

use serde_json::Value;

use super::ToolError;
use super::served::Served;
use crate::search::{SearchError, SearchRequest};

pub(super) fn search(served: &Served, arguments: &Value) -> Result<Value, ToolError> {
    let request: SearchRequest =
        serde_json::from_value(arguments.clone()).map_err(|error| SearchError::BadArguments {
            message: error.to_string(),
        })?;
    let scan = served.scan()?;
    let response = scan.search(&request)?;
    Ok(serde_json::to_value(&response).expect("an answer of strings and numbers is JSON"))
}
