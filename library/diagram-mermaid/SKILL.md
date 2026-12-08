---
name: diagram-mermaid
description: >
  Guide to software diagrams in Mermaid syntax. Types: class, sequence,
  flowchart, ERD, C4, architecture, state, git graph, pie, gantt, and others.
when_to_use: >
  Use when you create, visualize, or document software with diagrams, or
  explain architecture, database design, code structure, or user or
  application flows, or for "diagram", "visualize", "model", "map out", "show
  the flow".
metadata:
  kind: tool
  category: diagrams
  claims:
    artefact: [diagram]
  placement: full
  intents:
    - draw a diagram in a plan or document
    - show a flow as a diagram
    - model a database or a class design
  files:
    - { path: references/advanced-features.md, role: topic, when: "you need themes, styling or layout options" }
    - { path: references/architecture-diagrams.md, role: topic, when: "you draw cloud services or infrastructure" }
    - { path: references/c4-diagrams.md, role: topic, when: "you draw a C4 diagram" }
    - { path: references/class-diagrams.md, role: topic, when: "you draw a class diagram or a domain model" }
    - { path: references/erd-diagrams.md, role: topic, when: "you draw an entity relationship diagram" }
    - { path: references/flowcharts.md, role: topic, when: "you draw a flowchart" }
    - { path: references/sequence-diagrams.md, role: topic, when: "you draw a sequence diagram" }
---

# Mermaid Diagramming

Mermaid draws diagrams from text. First line declares diagram type (`classDiagram`, `sequenceDiagram`, `flowchart`). `%%` starts a comment.

## Choose Type

| Type | First line | Use for |
| --- | --- | --- |
| Flowchart | `flowchart TD` | Process, algorithm, decision, user journey, pipeline, boxes + arrows of a design |
| Sequence | `sequenceDiagram` | Messages between parts over time: API call, login, service calls |
| Class | `classDiagram` | Domain model, types + their relations |
| ERD | `erDiagram` | Database tables, keys, cardinality |
| State | `stateDiagram-v2` | State machine, lifecycle of one thing |
| C4 | `C4Context`, `C4Container`, `C4Component` | Architecture at system, container, component level |
| Architecture | `architecture-beta` | Cloud services + infrastructure (Mermaid v11.1+) |
| Gantt, git graph, pie, bar | `gantt`, `gitGraph`, `pie`, `xychart-beta` | Timeline, branches, data |

## Quick Start Examples

### Class Diagram (Domain Model)

```mermaid
classDiagram
    Title -- Genre
    Title *-- Season
    Title *-- Review
    User --> Review : creates

    class Title {
        +string name
        +int releaseYear
        +play()
    }

    class Genre {
        +string name
        +getTopTitles()
    }
```

### Sequence Diagram (API Flow)

```mermaid
sequenceDiagram
    participant User
    participant API
    participant Database

    User->>API: POST /login
    API->>Database: Query credentials
    Database-->>API: Return user data
    alt Valid credentials
        API-->>User: 200 OK + JWT token
    else Invalid credentials
        API-->>User: 401 Unauthorized
    end
```

### Flowchart (User Journey)

```mermaid
flowchart TD
    Start([User visits site]) --> Auth{Authenticated?}
    Auth -->|No| Login[Show login page]
    Auth -->|Yes| Dashboard[Show dashboard]
    Login --> Creds[Enter credentials]
    Creds --> Validate{Valid?}
    Validate -->|Yes| Dashboard
    Validate -->|No| Error[Show error]
    Error --> Login
```

### ERD (Database Schema)

```mermaid
erDiagram
    USER ||--o{ ORDER : places
    ORDER ||--|{ LINE_ITEM : contains
    PRODUCT ||--o{ LINE_ITEM : includes

    USER {
        int id PK
        string email UK
        string name
        datetime created_at
    }

    ORDER {
        int id PK
        int user_id FK
        decimal total
        datetime created_at
    }
```

### State Diagram (Lifecycle)

```mermaid
stateDiagram-v2
    [*] --> Draft
    Draft --> Sent : send
    Sent --> Paid : payment received
    Sent --> Overdue : due date passed
    Overdue --> Paid : payment received
    Paid --> [*]
```

## Detailed References

IF diagram needs more than its Quick Start example, THEN read reference file of its type:

| Read | When diagram needs |
| --- | --- |
| `diagram-mermaid/references/class-diagrams.md` | Relationships (association, composition, aggregation, inheritance), multiplicity, stereotypes, generics |
| `diagram-mermaid/references/sequence-diagrams.md` | Actors, sync/async messages, activations, loops, alt/opt/par/break blocks, notes |
| `diagram-mermaid/references/flowcharts.md` | Node shapes, link types, subgraphs, styling |
| `diagram-mermaid/references/erd-diagrams.md` | Keys, cardinality markers, identifying lines, junction tables |
| `diagram-mermaid/references/c4-diagrams.md` | System context, container, component diagrams, boundaries, layout |
| `diagram-mermaid/references/architecture-diagrams.md` | Cloud services, groups, icons, edges |
| `diagram-mermaid/references/advanced-features.md` | Themes, layout, look, click links, accessibility, export, HTML embed |

IF type has no reference file (state, gantt, git graph, pie, bar, mindmap, timeline), THEN use official syntax page: `https://mermaid.js.org/syntax/<type>.html`. Example: `stateDiagram.html`, `gantt.html`, `gitgraph.html`.

## Rules

- [ ] One diagram = one concept. IF more than about 15 nodes, THEN split into focused views.
- [ ] Labels name the thing or the data that moves. Same name as in code or text.
- [ ] IF diagram needs a key word of a type, THEN use the syntax of its reference file. Do not guess a key word: unknown words break the diagram, and unknown config fails with no error.

## Common Pitfalls

| Pitfall | Fix |
| --- | --- |
| Label holds `(`, `)`, `[`, `]`, `{`, `}`, `"`, `:`, `;`, `#`, or `<` | Quote it: `A["mid = (low + high) / 2"]`. Write `#quot;` for `"` in a quoted label. |
| Flowchart node text or id is `end` in lower case | Write `End` or `END`. Lower-case `end` closes a subgraph. |
| Node id after link starts with `o` or `x`: `dev---ops` draws a circle edge to `ps` | Put a space before the id, or capitalize it: `dev--- ops`, `dev---Ops`. |
| `{}` inside `%%` comment | Remove braces from comments. |
| `%%{init: ...}%%` directive | Use frontmatter `config:` (see `diagram-mermaid/references/advanced-features.md`). |
| Type that target renderer does not know (`architecture-beta`, `look: handDrawn` on Mermaid v10) | Check version of renderer. IF older, THEN use flowchart. |

## Validate

DO render + correct UNTIL diagram renders with no error OR 3 rounds done.

- IF `mmdc` (Mermaid CLI) is installed, THEN run `mmdc -i input.mmd -o /tmp/out.svg`. It prints parse error + line.
- ELSE IF `npx` works, THEN run `npx -p @mermaid-js/mermaid-cli mmdc -i input.mmd -o /tmp/out.svg`.
- ELSE read diagram line by line against Common Pitfalls. Tell caller that diagram was not rendered.

`mmdc` needs a headless browser. Docker form: `docker run --rm -v "$(pwd)":/data minlag/mermaid-cli -i /data/input.mmd -o /data/output.png`.

GitHub, GitLab, VS Code (with Mermaid extension), Notion, Obsidian, and Confluence render Mermaid in Markdown. Their Mermaid version can be older than the CLI.
