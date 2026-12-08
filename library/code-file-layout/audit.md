# AUDIT

Rules that each hit can break, and the words, are in `code-file-layout/SKILL.md`.

Rust: read `code-file-layout/audit-code.md`.

Run from package folder. Each hit = candidate. Read hit before you report it.

Find:

- [ ] size: files near 500-line limit (skip generated code)
- [ ] children: folder must hold root file + min 2 children (asset folders are skipped)
- [ ] root file beside its folder: forbidden
- [ ] module graph: who imports who
- [ ] forbidden names
- [ ] public item that no code outside package can reach (0 = good)

From module graph, find:

- [ ] Cycle between siblings.
- [ ] Shared data module that imports job module.
- [ ] Code that names child of other folder.
- [ ] Module with one user that lives outside folder of that user.
- [ ] Path from package root where relative path is correct, or reverse.

## Report

| Where | Rule broken | Evidence | Fix |
| --- | --- | --- | --- |
| `src/figure/` | 1 child | holds only `refine.rs` | extract second joint `sheet` |

- [ ] Give tree before + tree after.
- [ ] Give count of children for each folder.
- [ ] Give largest file + its line count.
- [ ] IF whole package breaks one rule the same way (each folder has root file beside it), THEN report one finding, not one for each folder.
- [ ] "No defects" = valid result. Do not invent defects.
