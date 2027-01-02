# Search a skill library, and check it

This guide is for the author of a skill library and for the program that calls it. It says what a skill header holds, which rules `super-skills check` holds it to, and how the tool `search` turns a request form into an ordered list of skills. Every example below was run with `super-skills call`, which takes the JSON arguments of one tool on stdin and prints its answer as one JSON line. A server over MCP answers with the same text.

1. Give each skill a header, with a `metadata` map that uses only terms of the vocabulary (sections 2 and 3).
2. Run `super-skills check <folder>` until each skill prints `ok` (section 4).
3. Serve the folder with `--library <folder>`, and send one request form for each task to `search` (sections 5 to 8).

**Two costs to know first.**

- `cargo install super-skills` builds SQLite from its C source, because the keyword search runs on SQLite FTS5. It needs a C compiler on the machine, such as `cc`, `gcc` or `clang`.
- Equal order of keyword hits across processor types is checked, not proven. Lookup C ranks by bm25, a sum of floating-point numbers. CI gives every recorded answer byte for byte on arm64 and on x86-64, but a request outside that set could still order two near-equal hits differently. Lookups A and B use no scores. Section 9 says what is promised.

## 1. The layout of a library

A library is a flat folder of skill folders. The folder name of a skill is its `name`.

```
skills/
  py-unit-tests/
    SKILL.md
    fixtures.md
  release-notes/
    SKILL.md
```

The binary embeds its own library and the vocabulary. A served folder needs no other file: a `vocab/terms.json` beside it is not read, so the vocabulary that `head` shows is the vocabulary that the check and the search use.

## 2. The header

A skill is a folder with a `SKILL.md`. Its header is YAML between two `---` lines, and holds these keys:

| Key | What it holds |
| --- | --- |
| `name` | The folder name: lowercase letters and digits in groups joined by single hyphens, at most 64 characters. |
| `description` | What the skill is. Its first 30 words are the `card` that a search answers. |
| `when_to_use` | When to use it. It starts with `Use when`. |
| `metadata` | The map that a search reads (below). Optional. |
| `license`, `compatibility`, `allowed-tools` | The other keys of the Agent Skills format. Optional. Neither the check nor the search reads them. |

No other key is allowed (rule H8). A reader of skills drops a key it does not know and says nothing, so a misspelt key, or a key that only one reader knows, is lost to every other.

This is `skills/py-unit-tests/SKILL.md`:

```markdown
---
name: py-unit-tests
description: Rules for Python unit tests with pytest. One behaviour per test, a name that says it, no network.
when_to_use: Use when you write or change a Python unit test.
metadata:
  kind: rule
  category: testing
  claims:
    activity: [test]
    artefact: [unit-test]
  placement: full
  scope: { languages: [python] }
  not_when: "Tests in a language other than Python."
  intents:
    - write a pytest unit test
    - name a Python test
    - share setup between Python tests
  files:
    - { path: fixtures.md, role: topic, when: "you share setup between tests" }
---

# Python unit tests

- Test one behaviour in each test.
- Name the test after the behaviour: `test_refund_over_total_is_refused`.
- Do not call the network. Use a fake.
- IF tests share setup, THEN read `py-unit-tests/fixtures.md`.
```

To send a reader to another file, the text names it as a code span `<skill>/<file>.md`, a path from the folder that holds the skill folders. Rule B4 checks that the file exists.

`skills/release-notes/SKILL.md` has no `metadata` map. A search finds it by keyword only, on its name, its card and its `when_to_use`, and always with a question to confirm it:

```markdown
---
name: release-notes
description: How this team writes release notes for a version.
when_to_use: Use when you write release notes, or when the user says "release notes".
---

# Release notes

- One line for each change a user can see.
```

### The keys of the `metadata` map

| Key | What to write | Rule |
| --- | --- | --- |
| `kind` | One term of `kinds`. | M1 |
| `category` | One term of `categories`. | M2 |
| `claims` | What the skill is for, in terms only. `facts` is a map, such as `{ writes_code: true, languages: [ts] }`. `activity`, `touches`, `quality` and `artefact` are lists of terms. No other field. | M3 |
| `placement` | `full` or `open-when`: how a caller that chooses the skill gives it to an agent. `full`: the whole `SKILL.md` goes into the agent's prompt. `open-when`: the prompt names the skill and the case, and the agent reads it only in that case. | M4 |
| `scope` | Conditions that code checks. Each key is a scope key, and each value is a list of one or more allowed values, such as `{ languages: [python] }`. | M5 |
| `not_when` | One line: when the skill does not apply. Required when `scope` has a key. A search never searches this text; it returns it beside the item. | M6 |
| `intents` | 3 to 5 phrases, none empty. Each phrase is a request that the skill answers. | M7, M14 |
| `files` | One item for each file of the folder except `SKILL.md`: `path` and `role`. The role is `topic` for a file on one subject, `language` for the text of one programming language, or `code` for the code examples of one topic file in one language (its code twin). A topic `measure.md` may have a twin in each language, side by side: `measure-<lang>.md` or `<lang>/measure.md`, such as `measure-go.md` and `python/measure.md`; `measure-code.md` names the twin of a topic with one language only. A `language` or `code` item also has `language`, a language term, and a file named for a language must declare that language. `when` (the case in which to open the file) and `intents` (1 to 5 phrases) are optional. | M8, M9 |
| `open_when` | What an agent may open, and when. `{ skill, when }` names another skill, `{ file, when }` a file of this skill, and `{ skill, file, when }` a file of another skill. `when` is required, and the target must exist. | M10 |
| `requires`, `replaces` | Lists of names of skills that exist. A search returns a required skill with the skill that requires it, and drops a replaced skill with the reason `replaced by <skill>`. | M11 |
| `max_topics` | A positive whole number: the most topic files that one search returns for this skill. Left out, it is 5. | M12 |
| (whole map) | The keys above hold at most 120 words together. Keys and file paths do not count. | M13 |

Other keys under `metadata`, such as `author`, are ignored.

**Write what the skill is for, not what it mentions.** A claim is the author's statement that the skill serves that term. A word in the text is not a claim. A rule for code in any language has no `scope.languages`, or a task in another language would lose it. Text for one language goes in a language file of the skill, such as `{ path: rust.md, role: language, language: rust }`, which a search gives only to a task in that language.

**When the body sends an agent to another skill**, declare it as an `open_when` item with the same case.

The skills that `requires` and the `skill` of `open_when` name are the links of the skill. A skill named in a code span of the text, alone or as `<skill>/<file>`, must be one of them (rule B6). The links give the skill its layer, which `list`, `describe`, a search item and `head` `tree` show: an atom links to no skill, and a molecule links to at most 3 skills, each an atom (rule M15). A library that breaks M15 shows an organism: a skill that links to a skill that is not an atom. `add --with-links` copies a skill with each skill that it links to.

The check cannot judge the first two paragraphs. Make sure of them by eye.

## 3. The vocabulary, version 4

Every term of a `metadata` map comes from the vocabulary that the binary holds: `vocab/terms.json` (the terms) and `vocab/aliases.json` (free words that a search maps onto a term). `head` with `include: ["vocabulary"]` answers every group with its terms and what each one means.

A term belongs to one group. The group decides which field of a header and which field of a request form may use it.

| Group | Header field | Request field | Lookup | Terms |
| --- | --- | --- | --- | --- |
| `kinds` | `kind` | `kinds` (filter) | none | `rule`, `method`, `tool`, `reference` |
| `categories` | `category` | `categories` (filter) | none | `coding-standards`, `testing`, `design`, `code-health`, `performance`, `review`, `diagrams`, `agent-instructions`, `version-control`, `writing` |
| `facts` | `claims.facts` | `facts` | A | `writes_code`, `languages`, `role`, `repo_has`, `repo_dependencies`, `latency_scale` |
| `scope_keys` | `scope` | none: checked against `facts` | the scope check of B | `writes_code`, `languages`, `latency_scale` |
| `activities` | `claims.activity` | `activity` | B | `build`, `fix`, `refactor`, `design`, `review`, `audit`, `test`, `document` |
| `touches` | `claims.touches` | `touches` | B | `system-boundary`, `file-layout`, `dependencies`, `outside-input`, `long-running`, `retry`, `unproven-approach`, `legacy-code`, `architecture`, `trade-offs`, `sub-agent`, `threads`, `allocation` |
| `qualities` | `claims.quality` | `must_have` | B | `latency`, `readability` |
| `artefacts` | `claims.artefact` | `artefacts` | B | `unit-test`, `contract-test`, `fitness-test`, `integration-test`, `diagram`, `plan`, `instructions`, `brief` |

The same word may be a term of two groups, and the group decides what it means: `design` and `review` are both activities and categories.

### Facts

A fact is something about the task that the caller states. A skill claims facts under `claims.facts`, and lookup A matches them. "Closed" means a value outside the list is an error. "Open" means any value is allowed: a pattern, when given, is checked.

| Fact | Type | Values | May a skill claim it? |
| --- | --- | --- | --- |
| `writes_code` | boolean | Closed: `true`, `false`. | Yes. |
| `languages` | list of text | Closed: `rust`, `go`, `c`, `cpp`, `python`, `js`, `ts`, `shell`, `java`, `kotlin`, `scala`, `csharp`, `swift`, `objc`, `dart`, `php`, `ruby`, `lua`, `haskell`, `elixir`, `r`, `sql`, `zig`, `perl`. | Yes. |
| `role` | text | Open, checked against `^[a-z0-9][a-z0-9-]*$`. | Yes. |
| `repo_has` | list of text | Open and not checked: paths of files in the repo, such as `Cargo.toml`. | Yes. |
| `repo_dependencies` | list of text | Open and not checked: names of packages the repo depends on. | Yes. |
| `latency_scale` | text | Closed: `ns_us` (nanoseconds to tens of microseconds) and `ms` (milliseconds or slower). | No. Only a `scope` reads it. |

The server reads no fact from a repo. A caller that knows `repo_has` or `repo_dependencies` sends them in the form.

`vocab/terms.json` marks each fact with `supplied_by`, which `head` shows with `include: ["vocabulary"]`: who is expected to fill the fact in a request form. `program` means a program finds the fact in the repo, such as the files and dependencies of the repo in `repo_has` and `repo_dependencies`, and no agent guesses it. `agent` means an agent reads the task and states the fact, such as `writes_code`, `languages`, `role` and `latency_scale`. The search reads neither value and treats every fact alike; `supplied_by` only tells the caller who should supply each fact.

In `claims.facts`, a value has the type of its fact: a boolean for `writes_code`, text for `role`, and a list of at least one value for the list facts. A fact claim holds when every fact it names holds for the request. A boolean or text fact holds when the request's value is equal. A list fact holds when the request's list shares at least one value with the claim's list. A fact the request leaves out does not hold.

A header uses the short name of a language. A request may also give a common full name: `typescript`, `javascript`, `golang`, `c++`, `c#` or `objective-c` is read as `ts`, `js`, `go`, `cpp`, `csharp` or `objc`.

### Scope keys

A scope key limits a skill that lookup B found. Each key names a closed fact, and its value in a header is a list of at least one allowed value of that fact. For each key, the result is "unknown" when the request leaves the fact out, "yes" when the request's value (or, for a list, any one of its values) is in the key's list, and "no" otherwise. The skill's scope result is "no" if any key gives "no", else "unknown" if any key gives "unknown", else "yes".

### Aliases

A word in a term field of a request that is not a term is not an error. When the alias table maps it onto a term of `activities`, `touches`, `qualities` or `artefacts`, the search uses that term, and an item found that way ranks after an item found by the term itself. A word that maps onto nothing is listed under `unrecognised` and searched by keyword.

## 4. Check before each publish

```console
$ super-skills check skills
ok skills/py-unit-tests
ok skills/release-notes
```

The argument is one skill folder, a `SKILL.md`, or a folder of skill folders. The check prints `ok <path>` for each skill that passes, and one line `<path>: <rule>: <what is wrong>` for each finding, in rule order. When there is a finding, it ends with one line `error: <n> findings in <m> of <k> skills` on stderr and exits 1. A path that does not exist, or a folder that holds no skill, gives one `error:` line and exit 1 before anything is checked. A file that is not a `SKILL.md` gives exit 2.

Here is a copy of `py-unit-tests` with six faults: the key `user-invocable`, a span `py-unit-tests/setup.md` that names no file, `kind: rules`, `artefact: [unit-tests]`, no `not_when`, and a file `notes.md` that `files` does not list.

```console
$ super-skills check py-unit-tests
py-unit-tests/SKILL.md: H8: `user-invocable` is not a header key; a header holds only name, description, when_to_use, metadata, license, compatibility and allowed-tools
py-unit-tests/SKILL.md: B4: py-unit-tests/setup.md is not a file of the skill `py-unit-tests`
py-unit-tests/SKILL.md: M1: kind `rules` is not one of rule, method, tool, reference
py-unit-tests/SKILL.md: M3: claims.artefact holds `unit-tests`, which is not one of unit-test, contract-test, fitness-test, integration-test, diagram, plan, instructions, brief
py-unit-tests/SKILL.md: M6: not_when is missing; a skill with a scope needs one line that says when not to use it
py-unit-tests/SKILL.md: M9: `notes.md` is in the skill folder, but files does not list it
error: 6 findings in 1 of 1 skills
```

**The skills a check knows** are the skills of the folder that holds the checked skill, and the skills of the library embedded in the binary. Rules B4, M10 and M11 look a skill up among them, so a skill checked alone still knows the skills beside it.

**The intent check, rule M14, runs on every check** and takes no option. It ranks the checked skills and the skills of the embedded library with the keyword search of lookup C (section 7), one query for each phrase of `intents`, and the phrase must find its own skill in the top five. A checked skill hides the embedded skill of the same name, as an earlier library hides a later one, so a new version of an embedded skill competes with the other skills and not with its old copy. The rule only shows that a phrase finds its skill among these skills: a phrase can still lose to a skill of another library that a caller serves beside yours.

### The rules of the header and the text

| Rule | Passes when |
| --- | --- |
| H1 | The header opens on line 1 with `---` and a later `---` line closes it. |
| H2 | The header is valid YAML and a mapping. |
| H3 | `name` is the folder name, in lowercase words joined by hyphens, at most 64 characters. |
| H4 | `description` is there, is not empty, and holds no "use when" phrase, such as `Use when` or `Use whenever`. That text belongs in `when_to_use`. |
| H5 | `when_to_use` is there, is not empty, and starts with `Use when`. |
| H6 | YAML does not cut a plain `description` or `when_to_use` short: in a plain value, ` #` starts a comment. Fold the text with `>` or quote it. |
| H8 | Every header key is one of `name`, `description`, `when_to_use`, `metadata`, `license`, `compatibility`, `allowed-tools`. |
| H9 | `description` and `when_to_use` together have at most 60 words. A caller reads both for every skill it chooses among. |
| B1 | `SKILL.md` has text after the header. |
| B2 | `SKILL.md` has at most 500 lines. |
| B3 | Each link to a Markdown file points to a file of the same skill. A reader may be given one skill's folder alone. |
| B4 | Each code span `<name>/<file>.md` whose `<name>` is a skill that the check knows names a file of that skill that exists. A span whose first folder is no skill that the check knows is not checked, so a path of the project that a skill works on, such as `tests/integration/README.md`, is no finding. A span with a placeholder, such as `<skill>/<file>.md`, names no file. |
| B5 | The text after the header of `SKILL.md` has at most 1,500 words. Move the text for one step or one case into a sibling file. |
| B6 | Each other skill that a code span of the skill's files names, as `<skill>` or `<skill>/<file>`, is a skill that the header links to in `requires` or `open_when`. A name that the header does not declare is a link that no search, layer or check sees. |

There is no rule H7.

### The rules of the `metadata` map

| Rule | Passes when |
| --- | --- |
| M1 | `metadata.kind` is a term of `kinds`. |
| M2 | `metadata.category` is a term of `categories`. |
| M3 | `metadata.claims` holds only `facts`, `activity`, `touches`, `quality` and `artefact`, and each claim is a term that a skill may claim, with a value of the right type. |
| M4 | `metadata.placement` is `full` or `open-when`. |
| M5 | Each key of `metadata.scope` is a scope key, with a list of at least one allowed value. |
| M6 | `metadata.not_when` is one line, and is there when `scope` has a key. |
| M7 | `metadata.intents` holds 3 to 5 pieces of text, none empty. |
| M8 | Each `files` item has a `path` other than `SKILL.md`, a `role` of `topic`, `language` or `code`, and a language term when the role is `language` or `code`. A `language` or `code` file whose path names a language (`<lang>.md`, `<lang>/…`, `…-<lang>.md`) declares that language. Its own `intents`, if any, are 1 to 5 pieces of text. |
| M9 | `files` lists every file of the folder except `SKILL.md`, and every file that it lists is in the folder. Hidden files such as `.DS_Store` do not count. |
| M10 | Each `open_when` item has `when`, and its skill or file exists. |
| M11 | Each skill that `requires` or `replaces` names exists. |
| M12 | `max_topics` is a positive whole number. |
| M13 | The map holds at most 120 words, not counting keys or file paths. |
| M14 | Each phrase of `intents` finds its own skill in the top five of a keyword search among the checked skills and the skills of the library embedded in the binary. A checked skill hides the embedded skill of the same name. |
| M15 | The header links to at most 3 skills, and each skill it links to is an atom, which links to no skill. So every skill is an atom or a molecule. |

Rules M1 to M13 and M15 run only on a map that holds at least one key of the table of section 2. A header with no `metadata` map gets no finding, and neither does a map that holds only other keys. A map with `category` and no `kind` gets `M1: kind is missing; give one of rule, method, tool, reference`.

## 5. The tools and the door

`super-skills call <tool>` reads the JSON arguments of one tool on stdin (empty stdin means `{}`) and prints one JSON line. It exits 0 with the answer, 1 with a refusal `{"code": "...", "message": "..."}` on stdout, and 2 for wrong use of the command.

| Option | What it does |
| --- | --- |
| `--library <folder>` | A folder of skill folders. Give it more than once for several folders. When two folders hold a skill of the same name, the earlier folder wins for the whole skill. The embedded library comes after every folder. |
| `--only` | Leave the embedded library out. It needs a `--library`. |

The `library` of an item is `super-skills` for the embedded library and the base name of the folder otherwise. The folders are read again on each call, so a changed file shows at once. A folder directly inside a served folder that holds no `SKILL.md` is left out, and `head` with `"skipped"` names it.

```console
$ echo '{}' | super-skills call head --only --library skills
{"protocol":"skills/2","library":"skills","version":"sha256:2443dfa5d6cccb61bd2e62ccf8a5bd510957aafe5e2a1b42db9516dd3c47da14","skills":2,"vocabulary":"4","engine":"super-skills/0.6.0 sqlite/3.54.1"}
```

| Tool | Takes | Answers |
| --- | --- | --- |
| `head` | Nothing, or `include` with any of `"vocabulary"`, `"names"`, `"skipped"` and `"tree"`. | `protocol` (`skills/2`), `library` (the name of the first library), `version`, `skills` (how many are served), `vocabulary` (`"4"`) and `engine`. `include` adds, in this order: `terms` (each group of the vocabulary, with its terms and what each one means), `names` (the name of each served skill, sorted), `skipped` (the folders left out) and `tree` (each category in name order, with each of its skills as `{"skill", "layer", "card"}`, and `"role"` when the skill claims one, which is the value that a form sends as the fact `role` to find it; a skill with no `metadata` is only in `names`). None of them changes `version` or `skills`. |
| `search` | `requests` (required), `limit`, `cursor`, `kinds`, `categories`, `token_budget`, `keep_hashes`. | `index_version` and one result for each request form. |

`version` changes when a served file or the vocabulary version changes, and not otherwise. It is built from one line for each served file, `<skill>/<file>`, a tab and the file's SHA-256, sorted, then the line `vocabulary`, a tab and the vocabulary version. The whole text is hashed once: `version` is `sha256:` and that hash. Each search answer carries the same value as `index_version`. `engine` names the crate version and the SQLite version that the binary holds.

| Code | When | What the caller does |
| --- | --- | --- |
| `bad_arguments` | The arguments do not have the right form, such as an unknown field. | Correct the call. |
| `bad_cursor` | The `cursor` cannot be read, or belongs to another request. | Search again without it. |
| `stale_cursor` | The library changed since the cursor was made. | Search again without it. |
| `unreadable` | A file or a folder cannot be read. | Report it. |
| `search_failed` | The keyword search failed. | Report it. |
| `unknown_tool` | The call names no tool. The message names the four tools. | Correct the call. |

## 6. The request form

| Field | What it takes |
| --- | --- |
| `requests` | A list of request forms, one for each task. Required. |
| `limit` | The most items in each result. Left out, 10. |
| `cursor` | The `cursor` of an earlier result. `requests` must then hold that one request, as it was sent. |
| `kinds`, `categories` | Lists of terms. Only skills of these kinds or categories are returned. |
| `token_budget` | The most tokens that one result may cost, 1 or more. Left out, 1000 for each item of `limit`: 10,000 for a page of 10. |
| `keep_hashes` | `true` to add the `sha256` of every item and file, whatever the size. Left out, `false`: an answer holds no hash. |

Each request form takes:

| Field | What it takes | Lookup |
| --- | --- | --- |
| `id` | A name for the request, such as the task ID. Required. | |
| `facts` | A map of facts: `writes_code`, `languages`, `role`, `repo_has`, `repo_dependencies`, `latency_scale`. | A, and the scope check |
| `activity` | One activity term. | B |
| `touches` | A list of touches terms. | B |
| `must_have` | A list of quality terms. | B |
| `artefacts` | A list of artefact terms. | B |
| `needs` | At most 3 short keyword phrases in the task's own words, such as `error messages`. The smallest form is `{"id": "t", "needs": ["error messages"]}`. A need of more than 30 words is refused with `bad_arguments`, and so is an item of `activity`, `touches`, `must_have` or `artefacts`. | C |
| `evidence` | A list of `{ "term": ..., "quote": ... }`: the words of the task that justify a term. The words of `needs` and of each quote are the task's own words, which lookup A reads for the name of a tool skill. | A |

A field that the form does not know is refused with `bad_arguments`.

## 7. The three lookups

| Tier | Lookup | Finds a skill when |
| --- | --- | --- |
| A | Rules | Every fact that the skill claims in `claims.facts` holds for the request. A skill of kind `tool` also needs evidence: a `repo_has` or `repo_dependencies` fact that holds, or its name in the task's own words (`needs` and the `evidence` quotes). |
| B | Declared matches | The skill claims a term of `activity`, `touches`, `must_have` or `artefacts`. Code then checks its `scope` against the request's facts: met, the skill is returned; not met, it is left out and reported under `gaps` with its `not_when` line; unknown, it is returned with a `confirm` question. |
| C | Keyword search | A `needs` item, or a word that is not a term, matches the skill's name, its card, or its intents, its `when_to_use` and the `when` of each of its files. Common words such as `the`, `to` and `how` are not searched, so a need that holds no other word matches nothing. Words that a skill writes side by side count once more: the whole need, and each pair of adjacent words that are both searched. So a skill that writes `error type` ranks above one that holds `error` in one line and `type` in another, and a skill that quotes the need ranks first. The search uses SQLite FTS5 with bm25 weights 4 (name), 2 (card) and 3 (intents, `when_to_use` and `when` lines), one query for each need. It keeps at most 5 candidates for each need, each with at least half the score of the best one. When a need matches only words that more than half the skills hold, such as `code`, and more than 5 skills match, it keeps none: they would be picked by name alone. |

Lookups A and B read no statistics of the library, so adding other skills does not change what they find. Lookup C does: bm25 weighs a word by how many skills hold it. So every tier C item carries a `confirm` question, which the caller answers before it uses the skill, and no tier C item stands before a tier A or B item.

## 8. The answer

Each result holds `request`, `items`, `more`, `cursor`, `gaps`, `unrecognised` and `dropped`, and `over_budget` when the result is over its budget.

| Field of an item | What it holds |
| --- | --- |
| `skill`, `library` | The skill and the library that serves it. |
| `path` | `<skill>/SKILL.md`: the path of the entry file under the `dir` of `ingest`, the form in which the text of a skill names files. |
| `layer`, `links` | `atom` or `molecule` (`organism` in a library that breaks M15), and the served skills that the skill links to, so a caller can ingest them with no other call. |
| `kind`, `category` | From the header. Left out for a skill with no `metadata`. |
| `slot` | The need it fills: `rule`, `method`, `tool`, `reference`, `quality:<term>`, `artefact:<term>`, or `keyword` for a skill with no `metadata`. |
| `tier`, `why` | Which lookup found it, and one line that a person can check. A keyword match quotes the need it matched, such as `keyword: "write the release notes"`. |
| `card` | The first 30 words of `description`. Never the skill's text. |
| `not_when`, `confirm` | The skill's limit, and a yes or no question when one is needed. |
| `placement`, `words`, `sha256` | The header's placement, the number of words after its header, and, with `keep_hashes`, the SHA-256 of `SKILL.md`. |
| `files` | The files of the skill that match the request: topic files ranked by their `when` and `intents` against `needs`, at most `max_topics`, and a language file or code twin only when its language is in `facts.languages`: one twin of a topic for each such language. |
| `open_when` | The skill's own `open_when` items, and its topic files when no `needs` item chose one. A topic file with no `when` gets its path as its case. An item that names a skill and no file is followed by one item for each language file of that skill whose language the form names, with the same `when`. |

`more` is how many relevant skills come after this page, and `cursor` fetches them (`null` when `more` is 0). `dropped` lists the skills that another skill replaces or shadows. `gaps` lists each need that nothing matched, each skill that only its scope left out, and, when `writes_code` is true, each requested language that no served skill covers. A skill covers a language when it names it in `claims.facts.languages`, in `scope.languages`, or as the `language` of one of its files.

```console
$ echo '{"requests":[{"id":"T2","facts":{"writes_code":true,"languages":["go"]},"artefacts":["unit-test"]}]}' \
    | super-skills call search --only --library skills
{"index_version":"sha256:2443dfa5d6cccb61bd2e62ccf8a5bd510957aafe5e2a1b42db9516dd3c47da14","results":[{"request":"T2","items":[],"more":0,"cursor":null,"gaps":[{"need":"artefacts:unit-test","reason":"scope: languages go not in python","skill":"py-unit-tests","library":"skills","not_when":"Tests in a language other than Python."},{"need":"languages:go","reason":"no skill claims the language go"}],"unrecognised":[],"dropped":[]}]}
```

The scope is not met, so the skill is not returned, and the caller sees why with the skill's own `not_when` line. With `"languages":["python"]` and `"activity":"test"` the same skill is returned at tier B with `"why":"declared: artefact unit-test, activity test; scope met"`, its `path` `py-unit-tests/SKILL.md`, and no gap, because its scope covers Python. With no `languages`, the scope is unknown, and the item carries `"confirm":"Does the task have languages python?"`.

```console
$ echo '{"requests":[{"id":"T3","needs":["write the release notes"],"touches":["flaky-ci"]}]}' \
    | super-skills call search --only --library skills
{"index_version":"sha256:2443dfa5d6cccb61bd2e62ccf8a5bd510957aafe5e2a1b42db9516dd3c47da14","results":[{"request":"T3","items":[{"skill":"release-notes","library":"skills","path":"release-notes/SKILL.md","layer":"atom","links":[],"slot":"keyword","tier":"C","why":"keyword: \"write the release notes\"","card":"How this team writes release notes for a version.","confirm":"Is release-notes right for \"write the release notes\"?","words":13}],"more":0,"cursor":null,"gaps":[{"need":"touches:flaky-ci","reason":"no keyword match"}],"unrecognised":["touches:flaky-ci"],"dropped":[]}]}
```

`release-notes` has no `metadata`, so only the keyword search finds it, and the caller must confirm it. `flaky-ci` is no term, so it is listed under `unrecognised`, and its keyword search found nothing.

### The order of an answer

Every tier A item comes before every tier B item, and every tier B item before every tier C item, on every page. Inside tier A and inside tier B, each need of the request (a set of facts that a skill claims, or a term of the form) gets its first item before any need gets its second. Inside tier C, each `needs` item and each word that is not a term does the same. A need that an item of an earlier tier already fills waits until the other needs have an item. Among the items for one need, a skill of an earlier library comes first, then the skill that matches more needs, then a match on the term itself before a match through an alias, then the name. In tier C, the higher keyword score comes first, then the name. A skill that another item requires comes right after that item. So a keyword candidate never pushes a tier A or B item down the page, and a library served after yours, whose skills claim nothing that the request asks for, changes no tier A or B item and the rank of none.

### Paging

`limit` cuts the ordered list into pages. A page with `more` above 0 has a `cursor`. Send the same request again, alone in `requests`, with that `cursor` to get the next page; follow the cursors until `more` is 0. A cursor holds the offset of its next page, bound to one request and one `version` of the library: it gives `stale_cursor` when any served file has changed, and `bad_cursor` when it cannot be read or was made for another request.

```console
$ echo '{"requests":[{"id":"T3"}],"cursor":"nonsense"}' | super-skills call search --only --library skills
{"code":"bad_cursor","message":"the cursor cannot be read: it is not four parts joined by `.`; search again without it"}
```

### The size of an answer

Each result has a budget of tokens: `token_budget`, or 1000 for each item of `limit`. The estimate counts 2 tokens for each 5 bytes of the result's compact JSON, and 5 tokens for each 8 bytes of a hash of 64 hex digits. While a result is over its budget, the search takes these steps, one at a time:

1. It cuts each `why` and each `reason` of a gap before its first `; `, so `declared: artefact unit-test; scope met` becomes `declared: artefact unit-test`.
2. It leaves out `words`, then `placement`, of every item.
3. It moves the last item to the next page, one at a time, and counts it in `more` and `cursor`.

`files`, `open_when`, `path`, `layer`, `links` and a hash that `keep_hashes` asked for are never left out. A page always keeps its first item. If that item, with its files and open-when items, and the request's `gaps`, `unrecognised` and `dropped` are still over the budget, the result holds `"over_budget": true`. A result with no items holds it too when its `gaps`, `unrecognised` and `dropped` alone are over the budget. Every other result is within its budget and has no `over_budget` field. So a result costs at most 2.5 bytes for each token of its budget (25,000 bytes at the default), except a page marked `over_budget`.

## 9. Determinism

The same `version`, the same `engine` and the same request give the same bytes on one platform.

- `version` is the hash of every served file and the vocabulary version (section 5).
- `engine` names the crate version and the SQLite version that the binary holds. SQLite is built from source into the binary, and its version is pinned, because the keyword scores depend on it.
- Lookups A and B read no statistics of the library and use no scores. Which skills they find, and in what order, depends only on the request and on what each skill claims.
- The choice of topic files inside a found skill (section 8, `files`) ranks them with FTS5 and bm25 too, over that skill's own files only.
- Lookup C (SQLite FTS5 with bm25) reads statistics of the library: adding a skill can change its scores. Every tier C item carries a `confirm` question, and none stands before a tier A or B item.
- Equal order of keyword hits across processor types is checked, not proven. CI runs the recorded answers of `tests/e2e/recorded` on arm64 and on x86-64, and both give the same bytes. No test covers a request outside that set, or another processor type.
