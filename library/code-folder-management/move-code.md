# MOVE: Rust

Rust form of `code-folder-management/move.md`.

Hidden behavior to find:

| Item | Why move can break it |
| --- | --- |
| `include_str!`, `include_bytes!` | Path is relative to file that holds macro. |
| `env!("CARGO_MANIFEST_DIR")` joins | Path names folder. |
| `///` on type with derive macro (`JsonSchema`, `Parser`) | Macro reads doc comment as data. |
| `#[path]`, `build.rs`, `mod` in macro | Path names file. |
| Module path in string | Test filter, log target, `module_path!`, `type_name`. |

Procedure + proof: lint = clippy, format check = fmt, doc build = doc. Module declaration = `mod` line. Import = `use` line.
