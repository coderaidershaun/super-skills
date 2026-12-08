---
name: srv-layout
description: Rules for where files, modules and dependencies go, so a reader finds each thing where its name says.
when_to_use: Use when a task adds a module, a folder or a dependency.
metadata:
  kind: rule
  category: coding-standards
  claims:
    touches: [file-layout, dependencies, architecture]
  placement: full
  intents:
    - place a new module
    - add a dependency to a crate
    - split a folder that grew too big
---
# Layout

One module, one job. A folder name says what its files share. Add a dependency only when it saves more than it costs.
