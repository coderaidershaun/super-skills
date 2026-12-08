# Comment examples

Rules for each example are in `code-comments/SKILL.md`.

## Plain English (rule 3)

```rust
// bad — telegraphic
// mnl sort: near-sorted in. 4x per bench.

// bad — jargon
// Adapter at the ingest seam; deepens the module by hiding the transport.

// bad — plan reference + file path
// Phase 2 of the refactor plan: temporary until the loader lands. See src/loader/mod.rs.

// good — short plain English
// Manual sort because the input is almost sorted and insertion sort is 4x faster here in benchmarks.

// good — short plain English
// The exchange sends prices as strings, so parse them before comparing.
```

## Public API doc (entry 5)

```rust
// bad — restates name + type
/// Gets the user by id.
fn get_user(id: UserId) -> Option<User>

// good — says what type cannot
/// Returns `None` if the user was soft-deleted or never existed.
fn get_user(id: UserId) -> Option<User>
```
