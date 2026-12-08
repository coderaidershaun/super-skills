//! Provides end-to-end tests of the built binary and its embedded library of 32 skills, called as a user's harness calls it,
//! to support every door of the product so that a change that breaks a real caller fails here.

mod harness_store;
mod head_tree;
mod ingest_library;
mod languages;
mod library_headers;
mod orchestrator_flow;
mod recorded;
mod support;
