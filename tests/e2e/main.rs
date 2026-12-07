//! End-to-end tests of the joined product: the built binary serves its embedded library of 28
//! skills, and each test calls it through `super-skills-client` or a door, as a user's harness does.

mod harness_store;
mod head_tree;
mod ingest_library;
mod languages;
mod library_headers;
mod orchestrator_flow;
mod recorded;
mod support;
