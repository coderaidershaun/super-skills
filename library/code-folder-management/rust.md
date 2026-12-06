# Folder Management: Rust

Rust form of rules of `code-folder-management/SKILL.md`, under same heading. Package = crate.

## Words

| Term | Meaning |
| --- | --- |
| Module | One `.rs` file, or one folder with `mod.rs`. |
| Root file | `mod.rs` of folder. |
| Child | `mod.rs` is not child. |
| Top module | Module that `lib.rs` or `main.rs` declares. |

## RULES: tree

- [ ] Module with children = folder with `mod.rs`. Never `name.rs` beside `name/`.
- [ ] Module with no children = one file `name.rs`. Never folder with only `mod.rs`.
- [ ] Folder holds `mod.rs` + min 2 children.
- [ ] Root file holds: module comment, `mod` lines, re-exports, entry items of module. Nothing else.
- [ ] One order for `mod` lines + `use` lines in whole crate.

## RULES: names

- [ ] `mod foo;` per concept, not per type. `auth/`, not `auth_user.rs` + `auth_token.rs` + `auth_session.rs`.
- [ ] Module comment: `//!` in Rust.

## RULES: imports + visibility

- [ ] Path style: `super::` for parent or sibling in same folder. `crate::` for all else.
- [ ] Visibility: narrowest that compiles. Order: private, `pub(super)`, `pub(crate)`, `pub`.
- [ ] No re-export that has no user. No `#[allow(unused)]` to hide one.
